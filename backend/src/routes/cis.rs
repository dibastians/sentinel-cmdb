use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde_json::json;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    error::{AppError, AppResult},
    models::{CiFilter, CiHistoryItem, ConfigurationItem, UpsertCiRequest},
    routes::audit::write_audit,
    AppState,
};

pub async fn list_cis(
    State(state): State<AppState>,
    _auth_user: AuthUser,
    Query(filter): Query<CiFilter>,
) -> AppResult<Json<Vec<ConfigurationItem>>> {
    let q = filter
        .q
        .map(|s| format!("%{}%", s.trim().to_lowercase()))
        .filter(|s| s != "%%");

    let items = sqlx::query_as::<_, ConfigurationItem>(
        r#"
        SELECT id, ci_code, name, ci_type, status, environment, owner_name, owner_email,
               custodian_name, department, location, vendor, ip_address, hostname, version,
               confidentiality, integrity, availability, data_classification, criticality_score,
               iso_control_ref, review_due_date, warranty_expiry, description, attributes, tags,
               created_at, updated_at
        FROM configuration_items
        WHERE ($1::text IS NULL OR ci_type = $1)
          AND ($2::text IS NULL OR status = $2)
          AND ($3::text IS NULL OR environment = $3)
          AND ($4::text IS NULL OR data_classification = $4)
          AND (
              $5::text IS NULL
              OR LOWER(ci_code) LIKE $5
              OR LOWER(name) LIKE $5
              OR LOWER(COALESCE(owner_name, '')) LIKE $5
              OR LOWER(COALESCE(hostname, '')) LIKE $5
              OR LOWER(COALESCE(ip_address, '')) LIKE $5
          )
        ORDER BY criticality_score DESC, updated_at DESC
        "#,
    )
    .bind(filter.ci_type.filter(|s| !s.is_empty()))
    .bind(filter.status.filter(|s| !s.is_empty()))
    .bind(filter.environment.filter(|s| !s.is_empty()))
    .bind(filter.data_classification.filter(|s| !s.is_empty()))
    .bind(q)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(items))
}

pub async fn get_ci(
    State(state): State<AppState>,
    _auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ConfigurationItem>> {
    let item = sqlx::query_as::<_, ConfigurationItem>(
        r#"
        SELECT id, ci_code, name, ci_type, status, environment, owner_name, owner_email,
               custodian_name, department, location, vendor, ip_address, hostname, version,
               confidentiality, integrity, availability, data_classification, criticality_score,
               iso_control_ref, review_due_date, warranty_expiry, description, attributes, tags,
               created_at, updated_at
        FROM configuration_items
        WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("CI tidak ditemukan".into()))?;

    Ok(Json(item))
}

pub async fn create_ci(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(payload): Json<UpsertCiRequest>,
) -> AppResult<(StatusCode, Json<ConfigurationItem>)> {
    auth_user.require_role(&["admin", "editor"])?;

    let item = sqlx::query_as::<_, ConfigurationItem>(
        r#"
        INSERT INTO configuration_items (
            ci_code, name, ci_type, status, environment, owner_name, owner_email,
            custodian_name, department, location, vendor, ip_address, hostname, version,
            confidentiality, integrity, availability, data_classification, iso_control_ref,
            review_due_date, warranty_expiry, description, attributes, tags, created_by, updated_by
        ) VALUES (
            $1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,$22,$23,$24,$25,$25
        )
        RETURNING id, ci_code, name, ci_type, status, environment, owner_name, owner_email,
                  custodian_name, department, location, vendor, ip_address, hostname, version,
                  confidentiality, integrity, availability, data_classification, criticality_score,
                  iso_control_ref, review_due_date, warranty_expiry, description, attributes, tags,
                  created_at, updated_at
        "#,
    )
    .bind(payload.ci_code.trim().to_uppercase())
    .bind(payload.name.trim())
    .bind(payload.ci_type.trim().to_lowercase())
    .bind(payload.status.trim().to_lowercase())
    .bind(payload.environment.trim().to_lowercase())
    .bind(payload.owner_name.trim())
    .bind(payload.owner_email)
    .bind(payload.custodian_name)
    .bind(payload.department)
    .bind(payload.location)
    .bind(payload.vendor)
    .bind(payload.ip_address)
    .bind(payload.hostname)
    .bind(payload.version)
    .bind(payload.confidentiality.trim().to_lowercase())
    .bind(payload.integrity.trim().to_lowercase())
    .bind(payload.availability.trim().to_lowercase())
    .bind(payload.data_classification.trim().to_lowercase())
    .bind(payload.iso_control_ref)
    .bind(payload.review_due_date)
    .bind(payload.warranty_expiry)
    .bind(payload.description)
    .bind(payload.attributes)
    .bind(payload.tags)
    .bind(auth_user.id)
    .fetch_one(&state.pool)
    .await?;

    let new_state = serde_json::to_value(&item).unwrap_or_else(|_| json!({}));
    sqlx::query(
        "INSERT INTO ci_history (ci_id, changed_by, change_type, new_state, summary) VALUES ($1, $2, 'created', $3, $4)",
    )
    .bind(item.id)
    .bind(auth_user.id)
    .bind(&new_state)
    .bind(format!("CI {} dibuat oleh {}", item.ci_code, auth_user.email))
    .execute(&state.pool)
    .await?;

    let _ = write_audit(
        &state.pool,
        Some(auth_user.id),
        Some(&auth_user.email),
        "CI_CREATED",
        "ci",
        Some(&item.id.to_string()),
        json!({ "ci_code": item.ci_code, "name": item.name, "ci_type": item.ci_type }),
    )
    .await;

    Ok((StatusCode::CREATED, Json(item)))
}

pub async fn update_ci(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpsertCiRequest>,
) -> AppResult<Json<ConfigurationItem>> {
    auth_user.require_role(&["admin", "editor"])?;

    let previous = sqlx::query_as::<_, ConfigurationItem>(
        r#"
        SELECT id, ci_code, name, ci_type, status, environment, owner_name, owner_email,
               custodian_name, department, location, vendor, ip_address, hostname, version,
               confidentiality, integrity, availability, data_classification, criticality_score,
               iso_control_ref, review_due_date, warranty_expiry, description, attributes, tags,
               created_at, updated_at
        FROM configuration_items
        WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("CI tidak ditemukan".into()))?;

    let updated = sqlx::query_as::<_, ConfigurationItem>(
        r#"
        UPDATE configuration_items SET
            ci_code = $2, name = $3, ci_type = $4, status = $5, environment = $6,
            owner_name = $7, owner_email = $8, custodian_name = $9, department = $10,
            location = $11, vendor = $12, ip_address = $13, hostname = $14, version = $15,
            confidentiality = $16, integrity = $17, availability = $18,
            data_classification = $19, iso_control_ref = $20, review_due_date = $21,
            warranty_expiry = $22, description = $23, attributes = $24, tags = $25,
            updated_by = $26, updated_at = NOW()
        WHERE id = $1
        RETURNING id, ci_code, name, ci_type, status, environment, owner_name, owner_email,
                  custodian_name, department, location, vendor, ip_address, hostname, version,
                  confidentiality, integrity, availability, data_classification, criticality_score,
                  iso_control_ref, review_due_date, warranty_expiry, description, attributes, tags,
                  created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(payload.ci_code.trim().to_uppercase())
    .bind(payload.name.trim())
    .bind(payload.ci_type.trim().to_lowercase())
    .bind(payload.status.trim().to_lowercase())
    .bind(payload.environment.trim().to_lowercase())
    .bind(payload.owner_name.trim())
    .bind(payload.owner_email)
    .bind(payload.custodian_name)
    .bind(payload.department)
    .bind(payload.location)
    .bind(payload.vendor)
    .bind(payload.ip_address)
    .bind(payload.hostname)
    .bind(payload.version)
    .bind(payload.confidentiality.trim().to_lowercase())
    .bind(payload.integrity.trim().to_lowercase())
    .bind(payload.availability.trim().to_lowercase())
    .bind(payload.data_classification.trim().to_lowercase())
    .bind(payload.iso_control_ref)
    .bind(payload.review_due_date)
    .bind(payload.warranty_expiry)
    .bind(payload.description)
    .bind(payload.attributes)
    .bind(payload.tags)
    .bind(auth_user.id)
    .fetch_one(&state.pool)
    .await?;

    sqlx::query(
        "INSERT INTO ci_history (ci_id, changed_by, change_type, previous_state, new_state, summary) VALUES ($1, $2, 'updated', $3, $4, $5)",
    )
    .bind(id)
    .bind(auth_user.id)
    .bind(serde_json::to_value(&previous).unwrap_or_else(|_| json!({})))
    .bind(serde_json::to_value(&updated).unwrap_or_else(|_| json!({})))
    .bind(format!("CI {} diperbarui oleh {}", updated.ci_code, auth_user.email))
    .execute(&state.pool)
    .await?;

    let _ = write_audit(
        &state.pool,
        Some(auth_user.id),
        Some(&auth_user.email),
        "CI_UPDATED",
        "ci",
        Some(&id.to_string()),
        json!({ "ci_code": updated.ci_code, "status": updated.status }),
    )
    .await;

    Ok(Json(updated))
}

pub async fn delete_ci(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    auth_user.require_role(&["admin"])?;

    let deleted: Option<(String,)> =
        sqlx::query_as("DELETE FROM configuration_items WHERE id = $1 RETURNING ci_code")
            .bind(id)
            .fetch_optional(&state.pool)
            .await?;

    let Some((ci_code,)) = deleted else {
        return Err(AppError::NotFound("CI tidak ditemukan".into()));
    };

    let _ = write_audit(
        &state.pool,
        Some(auth_user.id),
        Some(&auth_user.email),
        "CI_DELETED",
        "ci",
        Some(&id.to_string()),
        json!({ "ci_code": ci_code }),
    )
    .await;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_ci_history(
    State(state): State<AppState>,
    _auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<CiHistoryItem>>> {
    let history = sqlx::query_as::<_, CiHistoryItem>(
        r#"
        SELECT h.id, h.ci_id, u.email AS changed_by_email, h.change_type,
               h.previous_state, h.new_state, h.summary, h.created_at
        FROM ci_history h
        LEFT JOIN users u ON u.id = h.changed_by
        WHERE h.ci_id = $1
        ORDER BY h.created_at DESC
        LIMIT 50
        "#,
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(history))
}
