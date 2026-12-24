use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, FromRow)]
pub struct UserPublic {
    pub id: Uuid,
    pub email: String,
    pub full_name: String,
    pub role: String,
    pub department: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub email: String,
    pub full_name: String,
    pub password_hash: String,
    pub role: String,
    pub department: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: UserPublic,
}

#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub email: String,
    pub full_name: String,
    pub password: String,
    pub role: String,
    pub department: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ConfigurationItem {
    pub id: Uuid,
    pub ci_code: String,
    pub name: String,
    pub ci_type: String,
    pub status: String,
    pub environment: String,
    pub owner_name: String,
    pub owner_email: Option<String>,
    pub custodian_name: Option<String>,
    pub department: Option<String>,
    pub location: Option<String>,
    pub vendor: Option<String>,
    pub ip_address: Option<String>,
    pub hostname: Option<String>,
    pub version: Option<String>,
    pub confidentiality: String,
    pub integrity: String,
    pub availability: String,
    pub data_classification: String,
    pub criticality_score: i16,
    pub iso_control_ref: Option<String>,
    pub review_due_date: Option<NaiveDate>,
    pub warranty_expiry: Option<NaiveDate>,
    pub description: Option<String>,
    pub attributes: Value,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct UpsertCiRequest {
    pub ci_code: String,
    pub name: String,
    pub ci_type: String,
    #[serde(default = "default_status")]
    pub status: String,
    #[serde(default = "default_env")]
    pub environment: String,
    pub owner_name: String,
    pub owner_email: Option<String>,
    pub custodian_name: Option<String>,
    pub department: Option<String>,
    pub location: Option<String>,
    pub vendor: Option<String>,
    pub ip_address: Option<String>,
    pub hostname: Option<String>,
    pub version: Option<String>,
    #[serde(default = "default_medium")]
    pub confidentiality: String,
    #[serde(default = "default_medium")]
    pub integrity: String,
    #[serde(default = "default_medium")]
    pub availability: String,
    #[serde(default = "default_classification")]
    pub data_classification: String,
    pub iso_control_ref: Option<String>,
    pub review_due_date: Option<NaiveDate>,
    pub warranty_expiry: Option<NaiveDate>,
    pub description: Option<String>,
    #[serde(default = "default_json_obj")]
    pub attributes: Value,
    #[serde(default)]
    pub tags: Vec<String>,
}

fn default_status() -> String { "active".to_string() }
fn default_env() -> String { "production".to_string() }
fn default_medium() -> String { "medium".to_string() }
fn default_classification() -> String { "internal".to_string() }
fn default_json_obj() -> Value { serde_json::json!({}) }

#[derive(Debug, Deserialize)]
pub struct CiFilter {
    pub q: Option<String>,
    pub ci_type: Option<String>,
    pub status: Option<String>,
    pub environment: Option<String>,
    pub data_classification: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CiRelationshipView {
    pub id: Uuid,
    pub source_ci_id: Uuid,
    pub source_code: String,
    pub source_name: String,
    pub source_type: String,
    pub target_ci_id: Uuid,
    pub target_code: String,
    pub target_name: String,
    pub target_type: String,
    pub relationship_type: String,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateRelationshipRequest {
    pub source_ci_id: Uuid,
    pub target_ci_id: Uuid,
    pub relationship_type: String,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ImpactNode {
    pub ci_id: Uuid,
    pub ci_code: String,
    pub name: String,
    pub ci_type: String,
    pub status: String,
    pub criticality_score: i16,
    pub depth: i32,
    pub direction: String,
    pub relationship_type: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CiHistoryItem {
    pub id: Uuid,
    pub ci_id: Uuid,
    pub changed_by_email: Option<String>,
    pub change_type: String,
    pub previous_state: Option<Value>,
    pub new_state: Option<Value>,
    pub summary: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ChangeRequestView {
    pub id: Uuid,
    pub rfc_number: String,
    pub title: String,
    pub description: Option<String>,
    pub change_type: String,
    pub status: String,
    pub risk_level: String,
    pub implementation_plan: Option<String>,
    pub rollback_plan: Option<String>,
    pub scheduled_start: Option<DateTime<Utc>>,
    pub scheduled_end: Option<DateTime<Utc>>,
    pub requested_by_email: Option<String>,
    pub approved_by_email: Option<String>,
    pub approved_at: Option<DateTime<Utc>>,
    pub affected_cis: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateChangeRequest {
    pub title: String,
    pub description: Option<String>,
    #[serde(default = "default_change_type")]
    pub change_type: String,
    #[serde(default = "default_medium")]
    pub risk_level: String,
    pub implementation_plan: Option<String>,
    pub rollback_plan: Option<String>,
    pub scheduled_start: Option<DateTime<Utc>>,
    pub scheduled_end: Option<DateTime<Utc>>,
    #[serde(default)]
    pub ci_ids: Vec<Uuid>,
}

fn default_change_type() -> String { "normal".to_string() }

#[derive(Debug, Deserialize)]
pub struct UpdateChangeStatusRequest {
    pub status: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct AuditLogEntry {
    pub id: i64,
    pub actor_email: Option<String>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<String>,
    pub details: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct BucketCount {
    pub key: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct DashboardSummary {
    pub total_cis: i64,
    pub active_cis: i64,
    pub critical_cis: i64,
    pub relationships_count: i64,
    pub open_changes_count: i64,
    pub iso_reviews_due_30d: i64,
    pub by_type: Vec<BucketCount>,
    pub by_status: Vec<BucketCount>,
    pub by_classification: Vec<BucketCount>,
    pub recent_audits: Vec<AuditLogEntry>,
}
