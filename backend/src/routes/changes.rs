use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use serde_json::json;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    error::{AppError, AppResult},
    models::{ChangeRequestView, CreateChangeRequest, UpdateChangeStatusRequest},
    routes::audit::write_audit,
    AppState,
};

pub async fn list_changes(
    State(state): State<AppState>,
    _auth_user: AuthUser,
) -> AppResult<Json<Vec<ChangeRequestView>>> {
    let rows = sqlx::query_as::<_, ChangeRequestView>(
        r#"
        SELECT cr.id, cr.rfc_number, cr.title, cr.description, cr.change_type, cr.status,
               cr.risk_level, cr.implementation_plan, cr.rollback_plan,
               cr.scheduled_start, cr.scheduled_end,
               req.email AS requested_by_email,
               app.email AS approved_by_email,
               cr.approved_at,
               COALESCE(
                   ARRAY_AGG(DISTINCT ci.ci_code) FILTER (WHERE ci.ci_code IS NOT NULL),
                   ARRAY[]::text[]
               ) AS affected_cis,
               cr.created_at, cr.updated_at
        FROM change_requests cr
        LEFT JOIN users req ON req.id = cr.requested_by
        LEFT JOIN users app ON app.id = cr.approved_by
        LEFT JOIN change_request_cis crc ON crc.change_request_id = cr.id
        LEFT JOIN configuration_items ci ON ci.id = crc.ci_id
        GROUP BY cr.id, req.email, app.email
        ORDER BY cr.created_at DESC
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(rows))
}

pub async fn create_change(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(payload): Json<CreateChangeRequest>,
) -> AppResult<(StatusCode, Json<ChangeRequestView>)> {
    auth_user.require_role(&["admin", "editor"])?;

    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM change_requests")
        .fetch_one(&state.pool)
        .await?;
    let rfc_number = format!("RFC-{}-{:04}", Utc::now().format("%Y"), count + 1);
    let id = Uuid::new_v4();

    sqlx::query(
        r#"
        INSERT INTO change_requests (
            id, rfc_number, title, description, change_type, status, risk_level,
            implementation_plan, rollback_plan, scheduled_start, scheduled_end, requested_by
        ) VALUES ($1,$2,$3,$4,$5,'pending_approval',$6,$7,$8,$9,$10,$11)
        "#,
    )
    .bind(id)
    .bind(&rfc_number)
    .bind(payload.title.trim())
    .bind(payload.description)
    .bind(payload.change_type.trim().to_lowercase())
    .bind(payload.risk_level.trim().to_lowercase())
    .bind(payload.implementation_plan)
    .bind(payload.rollback_plan)
    .bind(payload.scheduled_start)
    .bind(payload.scheduled_end)
    .bind(auth_user.id)
    .execute(&state.pool)
    .await?;

    for ci_id in payload.ci_ids {
        let _ = sqlx::query(
            "INSERT INTO change_request_cis (change_request_id, ci_id, impact_role) VALUES ($1, $2, 'primary') ON CONFLICT DO NOTHING",
        )
        .bind(id)
        .bind(ci_id)
        .execute(&state.pool)
        .await;
    }

    let _ = write_audit(
        &state.pool,
        Some(auth_user.id),
        Some(&auth_user.email),
        "RFC_CREATED",
        "change_request",
        Some(&id.to_string()),
        json!({ "rfc_number": rfc_number, "title": payload.title }),
    )
    .await;

    let view = sqlx::query_as::<_, ChangeRequestView>(
        r#"
        SELECT cr.id, cr.rfc_number, cr.title, cr.description, cr.change_type, cr.status,
               cr.risk_level, cr.implementation_plan, cr.rollback_plan,
               cr.scheduled_start, cr.scheduled_end,
               req.email AS requested_by_email,
               app.email AS approved_by_email,
               cr.approved_at,
               COALESCE(
                   ARRAY_AGG(DISTINCT ci.ci_code) FILTER (WHERE ci.ci_code IS NOT NULL),
                   ARRAY[]::text[]
               ) AS affected_cis,
               cr.created_at, cr.updated_at
        FROM change_requests cr
        LEFT JOIN users req ON req.id = cr.requested_by
        LEFT JOIN users app ON app.id = cr.approved_by
        LEFT JOIN change_request_cis crc ON crc.change_request_id = cr.id
        LEFT JOIN configuration_items ci ON ci.id = crc.ci_id
        WHERE cr.id = $1
        GROUP BY cr.id, req.email, app.email
        "#,
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(view)))
}

/// Urutan status RFC. Perubahan hanya bisa dikerjakan setelah disetujui.
fn can_transition(from: &str, to: &str) -> bool {
    matches!(
        (from, to),
        ("draft", "pending_approval")
            | ("pending_approval", "approved" | "rejected")
            | ("approved", "in_progress" | "completed")
            | ("in_progress", "completed" | "rolled_back")
            | ("completed", "rolled_back")
    )
}

pub async fn update_change_status(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateChangeStatusRequest>,
) -> AppResult<Json<ChangeRequestView>> {
    let target_status = payload.status.trim().to_lowercase();

    // Only admin can approve or reject RFCs (segregation of duties - ISO 27001 A.5.3)
    if matches!(target_status.as_str(), "approved" | "rejected") {
        auth_user.require_role(&["admin"])?;
    } else {
        auth_user.require_role(&["admin", "editor"])?;
    }

    // Baris dikunci supaya dua orang tidak mengubah status yang sama bersamaan.
    let mut tx = state.pool.begin().await?;
    let (current, requested_by): (String, Option<Uuid>) =
        sqlx::query_as("SELECT status, requested_by FROM change_requests WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(|| AppError::NotFound("Change request tidak ditemukan".into()))?;

    if !can_transition(&current, &target_status) {
        return Err(AppError::BadRequest(format!(
            "Status RFC tidak bisa diubah dari '{current}' ke '{target_status}'"
        )));
    }
    if target_status == "approved" && requested_by == Some(auth_user.id) {
        return Err(AppError::Forbidden(
            "RFC buatan sendiri harus disetujui admin lain".into(),
        ));
    }

    if target_status == "approved" {
        sqlx::query(
            "UPDATE change_requests SET status = $2, approved_by = $3, approved_at = NOW(), updated_at = NOW() WHERE id = $1",
        )
        .bind(id)
        .bind(&target_status)
        .bind(auth_user.id)
        .execute(&mut *tx)
        .await?;
    } else {
        sqlx::query(
            "UPDATE change_requests SET status = $2, updated_at = NOW() WHERE id = $1",
        )
        .bind(id)
        .bind(&target_status)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    let _ = write_audit(
        &state.pool,
        Some(auth_user.id),
        Some(&auth_user.email),
        "RFC_STATUS_UPDATED",
        "change_request",
        Some(&id.to_string()),
        json!({ "from": current, "status": target_status }),
    )
    .await;

    let view = sqlx::query_as::<_, ChangeRequestView>(
        r#"
        SELECT cr.id, cr.rfc_number, cr.title, cr.description, cr.change_type, cr.status,
               cr.risk_level, cr.implementation_plan, cr.rollback_plan,
               cr.scheduled_start, cr.scheduled_end,
               req.email AS requested_by_email,
               app.email AS approved_by_email,
               cr.approved_at,
               COALESCE(
                   ARRAY_AGG(DISTINCT ci.ci_code) FILTER (WHERE ci.ci_code IS NOT NULL),
                   ARRAY[]::text[]
               ) AS affected_cis,
               cr.created_at, cr.updated_at
        FROM change_requests cr
        LEFT JOIN users req ON req.id = cr.requested_by
        LEFT JOIN users app ON app.id = cr.approved_by
        LEFT JOIN change_request_cis crc ON crc.change_request_id = cr.id
        LEFT JOIN configuration_items ci ON ci.id = crc.ci_id
        WHERE cr.id = $1
        GROUP BY cr.id, req.email, app.email
        "#,
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(view))
}

#[cfg(test)]
mod tests {
    use super::can_transition;

    #[test]
    fn rfc_harus_disetujui_sebelum_dikerjakan() {
        assert!(can_transition("pending_approval", "approved"));
        assert!(can_transition("approved", "completed"));
        assert!(!can_transition("pending_approval", "in_progress"));
        assert!(!can_transition("pending_approval", "completed"));
        assert!(!can_transition("rejected", "approved"));
        assert!(!can_transition("completed", "approved"));
    }
}
