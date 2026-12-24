use axum::{
    extract::State,
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use serde_json::json;

use crate::{
    auth::AuthUser,
    error::{AppError, AppResult},
    models::ConfigurationItem,
    routes::audit::write_audit,
    AppState,
};

#[derive(Debug, Deserialize)]
struct CsvImportRow {
    ci_code: String,
    name: String,
    ci_type: String,
    status: Option<String>,
    environment: Option<String>,
    owner_name: String,
    owner_email: Option<String>,
    custodian_name: Option<String>,
    department: Option<String>,
    location: Option<String>,
    vendor: Option<String>,
    ip_address: Option<String>,
    hostname: Option<String>,
    version: Option<String>,
    confidentiality: Option<String>,
    integrity: Option<String>,
    availability: Option<String>,
    data_classification: Option<String>,
    iso_control_ref: Option<String>,
}

pub async fn export_cis_csv(
    State(state): State<AppState>,
    _auth_user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let items = sqlx::query_as::<_, ConfigurationItem>(
        r#"
        SELECT id, ci_code, name, ci_type, status, environment, owner_name, owner_email,
               custodian_name, department, location, vendor, ip_address, hostname, version,
               confidentiality, integrity, availability, data_classification, criticality_score,
               iso_control_ref, review_due_date, warranty_expiry, description, attributes, tags,
               created_at, updated_at
        FROM configuration_items
        ORDER BY ci_code ASC
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    let mut wtr = csv::Writer::from_writer(vec![]);
    wtr.write_record([
        "ci_code",
        "name",
        "ci_type",
        "status",
        "environment",
        "owner_name",
        "owner_email",
        "custodian_name",
        "department",
        "location",
        "vendor",
        "ip_address",
        "hostname",
        "version",
        "confidentiality",
        "integrity",
        "availability",
        "data_classification",
        "criticality_score",
        "iso_control_ref",
    ])
    .map_err(|e| AppError::Internal(e.to_string()))?;

    for ci in items {
        wtr.write_record([
            ci.ci_code,
            ci.name,
            ci.ci_type,
            ci.status,
            ci.environment,
            ci.owner_name,
            ci.owner_email.unwrap_or_default(),
            ci.custodian_name.unwrap_or_default(),
            ci.department.unwrap_or_default(),
            ci.location.unwrap_or_default(),
            ci.vendor.unwrap_or_default(),
            ci.ip_address.unwrap_or_default(),
            ci.hostname.unwrap_or_default(),
            ci.version.unwrap_or_default(),
            ci.confidentiality,
            ci.integrity,
            ci.availability,
            ci.data_classification,
            ci.criticality_score.to_string(),
            ci.iso_control_ref.unwrap_or_default(),
        ])
        .map_err(|e| AppError::Internal(e.to_string()))?;
    }

    let bytes = wtr.into_inner().map_err(|e| AppError::Internal(e.to_string()))?;
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (header::CONTENT_DISPOSITION, "attachment; filename=\"sentinel-cmdb-cis.csv\""),
        ],
        bytes,
    ))
}

const CI_COLUMNS: &str = "id, ci_code, name, ci_type, status, environment, owner_name, owner_email,
    custodian_name, department, location, vendor, ip_address, hostname, version,
    confidentiality, integrity, availability, data_classification, criticality_score,
    iso_control_ref, review_due_date, warranty_expiry, description, attributes, tags,
    created_at, updated_at";

/// Menyimpan satu baris CSV beserta riwayatnya. Kolom yang kosong atau tidak ada
/// di CSV tidak menimpa data lama; untuk CI baru dipakai nilai bawaan.
async fn import_row(state: &AppState, user: &AuthUser, row: CsvImportRow) -> AppResult<()> {
    let lower = |v: Option<String>| v.map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty());
    let ci_code = row.ci_code.trim().to_uppercase();
    let name = row.name.trim().to_string();
    if ci_code.is_empty() || name.is_empty() || row.owner_name.trim().is_empty() {
        return Err(AppError::BadRequest("ci_code, name, dan owner_name wajib diisi".into()));
    }

    let mut tx = state.pool.begin().await?;
    let previous = sqlx::query_as::<_, ConfigurationItem>(&format!(
        "SELECT {CI_COLUMNS} FROM configuration_items WHERE ci_code = $1 FOR UPDATE"
    ))
    .bind(&ci_code)
    .fetch_optional(&mut *tx)
    .await?;

    let item = sqlx::query_as::<_, ConfigurationItem>(&format!(
        r#"
        INSERT INTO configuration_items AS c (
            ci_code, name, ci_type, status, environment, owner_name, owner_email,
            custodian_name, department, location, vendor, ip_address, hostname, version,
            confidentiality, integrity, availability, data_classification, iso_control_ref,
            created_by, updated_by
        ) VALUES (
            $1, $2, $3, COALESCE($4, 'active'), COALESCE($5, 'production'), $6, $7,
            $8, $9, $10, $11, $12, $13, $14,
            COALESCE($15, 'medium'), COALESCE($16, 'medium'), COALESCE($17, 'medium'),
            COALESCE($18, 'internal'), COALESCE($19, 'A.5.9'), $20, $20
        )
        ON CONFLICT (ci_code) DO UPDATE SET
            name = $2,
            ci_type = $3,
            status = COALESCE($4, c.status),
            environment = COALESCE($5, c.environment),
            owner_name = $6,
            owner_email = COALESCE($7, c.owner_email),
            custodian_name = COALESCE($8, c.custodian_name),
            department = COALESCE($9, c.department),
            location = COALESCE($10, c.location),
            vendor = COALESCE($11, c.vendor),
            ip_address = COALESCE($12, c.ip_address),
            hostname = COALESCE($13, c.hostname),
            version = COALESCE($14, c.version),
            confidentiality = COALESCE($15, c.confidentiality),
            integrity = COALESCE($16, c.integrity),
            availability = COALESCE($17, c.availability),
            data_classification = COALESCE($18, c.data_classification),
            iso_control_ref = COALESCE($19, c.iso_control_ref),
            updated_by = $20,
            updated_at = NOW()
        RETURNING {CI_COLUMNS}
        "#
    ))
    .bind(&ci_code)
    .bind(name)
    .bind(row.ci_type.trim().to_lowercase())
    .bind(lower(row.status))
    .bind(lower(row.environment))
    .bind(row.owner_name.trim())
    .bind(row.owner_email)
    .bind(row.custodian_name)
    .bind(row.department)
    .bind(row.location)
    .bind(row.vendor)
    .bind(row.ip_address)
    .bind(row.hostname)
    .bind(row.version)
    .bind(lower(row.confidentiality))
    .bind(lower(row.integrity))
    .bind(lower(row.availability))
    .bind(lower(row.data_classification))
    .bind(row.iso_control_ref)
    .bind(user.id)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO ci_history (ci_id, changed_by, change_type, previous_state, new_state, summary) VALUES ($1, $2, 'imported', $3, $4, $5)",
    )
    .bind(item.id)
    .bind(user.id)
    .bind(previous.and_then(|p| serde_json::to_value(p).ok()))
    .bind(serde_json::to_value(&item).ok())
    .bind(format!("CI {} diimpor dari CSV oleh {}", item.ci_code, user.email))
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(())
}

pub async fn import_cis_csv(
    State(state): State<AppState>,
    auth_user: AuthUser,
    body: String,
) -> AppResult<Json<serde_json::Value>> {
    auth_user.require_role(&["admin", "editor"])?;

    let mut rdr = csv::Reader::from_reader(body.as_bytes());
    let mut imported = 0usize;
    let mut failed: Vec<String> = Vec::new();

    for (idx, result) in rdr.deserialize::<CsvImportRow>().enumerate() {
        match result {
            Ok(row) => match import_row(&state, &auth_user, row).await {
                Ok(()) => imported += 1,
                Err(e) => failed.push(format!("Baris {}: {}", idx + 2, e)),
            },
            Err(e) => failed.push(format!("Baris {}: format CSV tidak valid ({})", idx + 2, e)),
        }
    }

    let _ = write_audit(
        &state.pool,
        Some(auth_user.id),
        Some(&auth_user.email),
        "CI_BULK_IMPORT_CSV",
        "ci",
        None,
        json!({ "imported": imported, "failed_count": failed.len() }),
    )
    .await;

    Ok(Json(json!({
        "imported": imported,
        "failed": failed
    })))
}
