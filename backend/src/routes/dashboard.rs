use axum::{extract::State, Json};

use crate::{
    auth::AuthUser,
    error::AppResult,
    models::{AuditLogEntry, BucketCount, DashboardSummary},
    AppState,
};

pub async fn summary(
    State(state): State<AppState>,
    _auth_user: AuthUser,
) -> AppResult<Json<DashboardSummary>> {
    let (total_cis,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM configuration_items")
        .fetch_one(&state.pool)
        .await?;

    let (active_cis,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM configuration_items WHERE status = 'active'")
            .fetch_one(&state.pool)
            .await?;

    let (critical_cis,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM configuration_items WHERE criticality_score >= 10",
    )
    .fetch_one(&state.pool)
    .await?;

    let (relationships_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM ci_relationships")
        .fetch_one(&state.pool)
        .await?;

    let (open_changes_count,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM change_requests WHERE status IN ('draft','pending_approval','approved','in_progress')",
    )
    .fetch_one(&state.pool)
    .await?;

    let (iso_reviews_due_30d,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM configuration_items WHERE review_due_date IS NOT NULL AND review_due_date <= CURRENT_DATE + INTERVAL '30 days'",
    )
    .fetch_one(&state.pool)
    .await?;

    let by_type = sqlx::query_as::<_, BucketCount>(
        "SELECT ci_type AS key, COUNT(*) AS count FROM configuration_items GROUP BY ci_type ORDER BY count DESC",
    )
    .fetch_all(&state.pool)
    .await?;

    let by_status = sqlx::query_as::<_, BucketCount>(
        "SELECT status AS key, COUNT(*) AS count FROM configuration_items GROUP BY status ORDER BY count DESC",
    )
    .fetch_all(&state.pool)
    .await?;

    let by_classification = sqlx::query_as::<_, BucketCount>(
        "SELECT data_classification AS key, COUNT(*) AS count FROM configuration_items GROUP BY data_classification ORDER BY count DESC",
    )
    .fetch_all(&state.pool)
    .await?;

    let recent_audits = sqlx::query_as::<_, AuditLogEntry>(
        "SELECT id, actor_email, action, entity_type, entity_id, details, created_at FROM audit_logs ORDER BY created_at DESC LIMIT 8",
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(DashboardSummary {
        total_cis,
        active_cis,
        critical_cis,
        relationships_count,
        open_changes_count,
        iso_reviews_due_30d,
        by_type,
        by_status,
        by_classification,
        recent_audits,
    }))
}
