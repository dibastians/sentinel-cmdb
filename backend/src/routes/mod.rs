pub mod audit;
pub mod auth;
pub mod changes;
pub mod cis;
pub mod csv_io;
pub mod dashboard;
pub mod relationships;
pub mod users;

use axum::{
    routing::{delete, get, patch, post},
    Router,
};

use crate::AppState;

pub fn api_router() -> Router<AppState> {
    Router::new()
        // Auth
        .route("/auth/login", post(auth::login))
        .route("/auth/me", get(auth::me))
        // Dashboard
        .route("/dashboard/summary", get(dashboard::summary))
        // Users (Admin)
        .route("/users", get(users::list_users).post(users::create_user))
        // Configuration Items (CI)
        .route("/cis", get(cis::list_cis).post(cis::create_ci))
        .route("/cis/:id", get(cis::get_ci).put(cis::update_ci).delete(cis::delete_ci))
        .route("/cis/:id/history", get(cis::get_ci_history))
        .route("/cis/:id/impact", get(relationships::impact_analysis))
        // Relationships / Graph
        .route("/relationships", get(relationships::list_relationships).post(relationships::create_relationship))
        .route("/relationships/:id", delete(relationships::delete_relationship))
        // Change Management (RFC)
        .route("/changes", get(changes::list_changes).post(changes::create_change))
        .route("/changes/:id/status", patch(changes::update_change_status))
        // Audit logs (ISO 27001 A.8.15)
        .route("/audit-logs", get(audit::list_audit_logs))
        // CSV Import / Export
        .route("/export/cis.csv", get(csv_io::export_cis_csv))
        .route("/import/cis.csv", post(csv_io::import_cis_csv))
}
