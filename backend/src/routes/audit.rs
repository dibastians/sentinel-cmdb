use axum::{
    extract::{Query, State},
    Json,
};
use serde::Deserialize;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{auth::AuthUser, error::AppResult, models::AuditLogEntry, AppState};

#[derive(Debug, Deserialize)]
pub struct AuditQuery {
    pub limit: Option<i64>,
    pub entity_type: Option<String>,
}

pub async fn write_audit(
    pool: &PgPool,
    actor_id: Option<Uuid>,
    actor_email: Option<&str>,
    action: &str,
    entity_type: &str,
    entity_id: Option<&str>,
    details: Value,
) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO audit_logs (actor_id, actor_email, action, entity_type, entity_id, details)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
    )
    .bind(actor_id)
    .bind(actor_email)
    .bind(action)
    .bind(entity_type)
    .bind(entity_id)
    .bind(details)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_audit_logs(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Query(query): Query<AuditQuery>,
) -> AppResult<Json<Vec<AuditLogEntry>>> {
    auth_user.require_role(&["admin", "viewer", "editor"])?;
    let limit = query.limit.unwrap_or(100).clamp(1, 500);

    let rows = sqlx::query_as::<_, AuditLogEntry>(
        r#"
        SELECT id, actor_email, action, entity_type, entity_id, details, created_at
        FROM audit_logs
        WHERE ($1::text IS NULL OR entity_type = $1)
        ORDER BY created_at DESC
        LIMIT $2
        "#,
    )
    .bind(query.entity_type)
    .bind(limit)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(rows))
}
