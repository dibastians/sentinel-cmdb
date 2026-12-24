use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde_json::json;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    error::{AppError, AppResult},
    models::{CiRelationshipView, CreateRelationshipRequest, ImpactNode},
    routes::audit::write_audit,
    AppState,
};

pub async fn list_relationships(
    State(state): State<AppState>,
    _auth_user: AuthUser,
) -> AppResult<Json<Vec<CiRelationshipView>>> {
    let rows = sqlx::query_as::<_, CiRelationshipView>(
        r#"
        SELECT r.id,
               r.source_ci_id, s.ci_code AS source_code, s.name AS source_name, s.ci_type AS source_type,
               r.target_ci_id, t.ci_code AS target_code, t.name AS target_name, t.ci_type AS target_type,
               r.relationship_type, r.notes, r.created_at
        FROM ci_relationships r
        JOIN configuration_items s ON s.id = r.source_ci_id
        JOIN configuration_items t ON t.id = r.target_ci_id
        ORDER BY r.created_at DESC
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(rows))
}

pub async fn create_relationship(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(payload): Json<CreateRelationshipRequest>,
) -> AppResult<(StatusCode, Json<CiRelationshipView>)> {
    auth_user.require_role(&["admin", "editor"])?;

    if payload.source_ci_id == payload.target_ci_id {
        return Err(AppError::BadRequest("CI tidak boleh berelasi dengan dirinya sendiri".into()));
    }

    let id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO ci_relationships (id, source_ci_id, target_ci_id, relationship_type, notes, created_by)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
    )
    .bind(id)
    .bind(payload.source_ci_id)
    .bind(payload.target_ci_id)
    .bind(payload.relationship_type.trim().to_lowercase())
    .bind(payload.notes)
    .bind(auth_user.id)
    .execute(&state.pool)
    .await?;

    let row = sqlx::query_as::<_, CiRelationshipView>(
        r#"
        SELECT r.id,
               r.source_ci_id, s.ci_code AS source_code, s.name AS source_name, s.ci_type AS source_type,
               r.target_ci_id, t.ci_code AS target_code, t.name AS target_name, t.ci_type AS target_type,
               r.relationship_type, r.notes, r.created_at
        FROM ci_relationships r
        JOIN configuration_items s ON s.id = r.source_ci_id
        JOIN configuration_items t ON t.id = r.target_ci_id
        WHERE r.id = $1
        "#,
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await?;

    let _ = write_audit(
        &state.pool,
        Some(auth_user.id),
        Some(&auth_user.email),
        "RELATIONSHIP_CREATED",
        "relationship",
        Some(&id.to_string()),
        json!({
            "source": row.source_code,
            "target": row.target_code,
            "type": row.relationship_type
        }),
    )
    .await;

    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn delete_relationship(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    auth_user.require_role(&["admin", "editor"])?;

    let res = sqlx::query("DELETE FROM ci_relationships WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Relasi tidak ditemukan".into()));
    }

    let _ = write_audit(
        &state.pool,
        Some(auth_user.id),
        Some(&auth_user.email),
        "RELATIONSHIP_DELETED",
        "relationship",
        Some(&id.to_string()),
        json!({}),
    )
    .await;

    Ok(StatusCode::NO_CONTENT)
}

/// Impact analysis using PostgreSQL Recursive CTE.
/// - downstream: CI lain yang bergantung pada CI ini (source -> target = ci_id)
/// - upstream:   CI yang dibutuhkan oleh CI ini (source = ci_id -> target)
pub async fn impact_analysis(
    State(state): State<AppState>,
    _auth_user: AuthUser,
    Path(ci_id): Path<Uuid>,
) -> AppResult<Json<Vec<ImpactNode>>> {
    let nodes = sqlx::query_as::<_, ImpactNode>(
        r#"
        WITH RECURSIVE upstream AS (
            SELECT r.target_ci_id AS ci_id, r.relationship_type, 1 AS depth, ARRAY[$1::uuid, r.target_ci_id] AS visited
            FROM ci_relationships r
            WHERE r.source_ci_id = $1
            UNION ALL
            SELECT r.target_ci_id, r.relationship_type, u.depth + 1, u.visited || r.target_ci_id
            FROM ci_relationships r
            JOIN upstream u ON r.source_ci_id = u.ci_id
            WHERE u.depth < 5 AND NOT (r.target_ci_id = ANY(u.visited))
        ),
        downstream AS (
            SELECT r.source_ci_id AS ci_id, r.relationship_type, 1 AS depth, ARRAY[$1::uuid, r.source_ci_id] AS visited
            FROM ci_relationships r
            WHERE r.target_ci_id = $1
            UNION ALL
            SELECT r.source_ci_id, r.relationship_type, d.depth + 1, d.visited || r.source_ci_id
            FROM ci_relationships r
            JOIN downstream d ON r.target_ci_id = d.ci_id
            WHERE d.depth < 5 AND NOT (r.source_ci_id = ANY(d.visited))
        )
        SELECT c.id AS ci_id, c.ci_code, c.name, c.ci_type, c.status, c.criticality_score,
               u.depth, 'upstream'::text AS direction, u.relationship_type
        FROM upstream u
        JOIN configuration_items c ON c.id = u.ci_id
        UNION ALL
        SELECT c.id AS ci_id, c.ci_code, c.name, c.ci_type, c.status, c.criticality_score,
               d.depth, 'downstream'::text AS direction, d.relationship_type
        FROM downstream d
        JOIN configuration_items c ON c.id = d.ci_id
        ORDER BY direction, depth, criticality_score DESC
        "#,
    )
    .bind(ci_id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(nodes))
}
