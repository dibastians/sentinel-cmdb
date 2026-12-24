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
            Ok(row) => {
                let res = sqlx::query(
                    r#"
                    INSERT INTO configuration_items (
                        ci_code, name, ci_type, status, environment, owner_name, owner_email,
                        custodian_name, department, location, vendor, ip_address, hostname, version,
                        confidentiality, integrity, availability, data_classification, iso_control_ref,
                        created_by, updated_by
                    ) VALUES (
                        $1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$20
                    )
                    ON CONFLICT (ci_code) DO UPDATE SET
                        name = EXCLUDED.name,
                        ci_type = EXCLUDED.ci_type,
                        status = EXCLUDED.status,
                        environment = EXCLUDED.environment,
                        owner_name = EXCLUDED.owner_name,
                        owner_email = EXCLUDED.owner_email,
                        department = EXCLUDED.department,
                        location = EXCLUDED.location,
                        updated_by = EXCLUDED.updated_by,
                        updated_at = NOW()
                    "#,
                )
                .bind(row.ci_code.trim().to_uppercase())
                .bind(row.name.trim())
                .bind(row.ci_type.trim().to_lowercase())
                .bind(row.status.unwrap_or_else(|| "active".into()).to_lowercase())
                .bind(row.environment.unwrap_or_else(|| "production".into()).to_lowercase())
                .bind(row.owner_name.trim())
                .bind(row.owner_email)
                .bind(row.custodian_name)
                .bind(row.department)
                .bind(row.location)
                .bind(row.vendor)
                .bind(row.ip_address)
                .bind(row.hostname)
                .bind(row.version)
                .bind(row.confidentiality.unwrap_or_else(|| "medium".into()).to_lowercase())
                .bind(row.integrity.unwrap_or_else(|| "medium".into()).to_lowercase())
                .bind(row.availability.unwrap_or_else(|| "medium".into()).to_lowercase())
                .bind(row.data_classification.unwrap_or_else(|| "internal".into()).to_lowercase())
                .bind(row.iso_control_ref.or_else(|| Some("A.5.9".into())))
                .bind(auth_user.id)
                .execute(&state.pool)
                .await;

                match res {
                    Ok(_) => imported += 1,
                    Err(e) => failed.push(format!("Baris {}: {}", idx + 2, e)),
                }
            }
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
