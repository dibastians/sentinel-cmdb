use chrono::{Duration, Utc};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{auth::hash_password, error::AppResult};

/// Membuat admin pertama dari ADMIN_EMAIL dan ADMIN_PASSWORD saat belum ada pengguna.
async fn create_first_admin(pool: &PgPool) -> AppResult<()> {
    let email = std::env::var("ADMIN_EMAIL").unwrap_or_default();
    let password = std::env::var("ADMIN_PASSWORD").unwrap_or_default();
    if email.trim().is_empty() || password.len() < 12 {
        tracing::warn!("Belum ada pengguna. Isi ADMIN_EMAIL dan ADMIN_PASSWORD (minimal 12 karakter), lalu jalankan ulang.");
        return Ok(());
    }

    sqlx::query(
        "INSERT INTO users (email, full_name, password_hash, role) VALUES (LOWER($1), 'Admin', $2, 'admin')",
    )
    .bind(email.trim())
    .bind(hash_password(&password)?)
    .execute(pool)
    .await?;
    tracing::info!("Admin pertama dibuat. Hapus ADMIN_PASSWORD dari .env.");
    Ok(())
}

pub async fn seed_if_empty(pool: &PgPool) -> AppResult<()> {
    let user_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;

    if user_count.0 > 0 {
        return Ok(());
    }

    if std::env::var("SEED_DEMO_DATA").as_deref() != Ok("true") {
        return create_first_admin(pool).await;
    }

    let demo_password = std::env::var("SEED_DEMO_PASSWORD").unwrap_or_default();
    if demo_password.len() < 12 {
        tracing::warn!("SEED_DEMO_DATA aktif, tetapi SEED_DEMO_PASSWORD belum diisi (minimal 12 karakter). Data contoh tidak dibuat.");
        return Ok(());
    }

    tracing::warn!("SEED_DEMO_DATA aktif: tiga akun contoh memakai password yang sama. Jangan dipakai di server.");
    tracing::info!("Seeding initial Sentinel CMDB users, CIs, relationships, and RFCs...");

    let admin_id = Uuid::new_v4();
    let ops_id = Uuid::new_v4();
    let auditor_id = Uuid::new_v4();

    sqlx::query(
        r#"
        INSERT INTO users (id, email, full_name, password_hash, role, department)
        VALUES
            ($1, 'admin@cmdb.local', 'Admin Utama', $4, 'admin', 'IT Governance'),
            ($2, 'ops@cmdb.local', 'Tim IT Ops', $5, 'editor', 'Infrastructure & DevOps'),
            ($3, 'auditor@cmdb.local', 'Auditor ISO 27001', $6, 'viewer', 'Risk & Compliance')
        "#,
    )
    .bind(admin_id)
    .bind(ops_id)
    .bind(auditor_id)
    .bind(hash_password(&demo_password)?)
    .bind(hash_password(&demo_password)?)
    .bind(hash_password(&demo_password)?)
    .execute(pool)
    .await?;

    let today = Utc::now().date_naive();
    let cis = vec![
        ("NET-FW-01", "FortiGate Perimeter Firewall", "network", "active", "production", "Network Ops", "ops@cmdb.local", "SOC Team", "Infrastructure", "DC Jakarta - Rack A1", "Fortinet", Some("10.0.0.1"), Some("fw-jkt-01"), Some("7.4.3"), "high", "critical", "critical", "restricted", "A.8.20", Some(today + Duration::days(18)), json!({"ha_pair": true, "throughput_gbps": 20}), vec!["perimeter", "security", "iso-scope"]),
        ("SRV-APP-01", "Core App Server 01", "server", "active", "production", "Platform Team", "ops@cmdb.local", "SysAdmin", "Engineering", "DC Jakarta - Rack B2", "Dell", Some("10.10.1.11"), Some("srv-app-01"), Some("Ubuntu 24.04 LTS"), "high", "high", "critical", "confidential", "A.8.9", Some(today + Duration::days(45)), json!({"cpu_cores": 16, "ram_gb": 64, "disk_tb": 2}), vec!["linux", "prod", "tier-1"]),
        ("SRV-APP-02", "Core App Server 02", "server", "active", "production", "Platform Team", "ops@cmdb.local", "SysAdmin", "Engineering", "DC Jakarta - Rack B3", "Dell", Some("10.10.1.12"), Some("srv-app-02"), Some("Ubuntu 24.04 LTS"), "high", "high", "high", "confidential", "A.8.9", Some(today + Duration::days(45)), json!({"cpu_cores": 16, "ram_gb": 64, "disk_tb": 2}), vec!["linux", "prod", "tier-1"]),
        ("DB-PG-01", "PostgreSQL Primary Cluster", "database", "active", "production", "DBA Team", "admin@cmdb.local", "DBA", "Data Platform", "DC Jakarta - Rack C1", "PostgreSQL", Some("10.20.0.10"), Some("db-pg-01"), Some("15.8"), "critical", "critical", "critical", "restricted", "A.8.13", Some(today + Duration::days(10)), json!({"backup": "daily-wal", "rpo_minutes": 15}), vec!["postgres", "pii", "critical"]),
        ("APP-ERP-01", "Portal ERP Internal", "application", "active", "production", "Business App Lead", "ops@cmdb.local", "AppOps", "Finance & Ops", "Hybrid Cloud", "In-House", None, Some("erp-core-01"), Some("2.8.0"), "critical", "critical", "high", "restricted", "A.5.9", Some(today + Duration::days(25)), json!({"sso": true, "mfa_required": true}), vec!["erp", "finance", "iso-scope"]),
        ("SAAS-M365", "Microsoft 365 Enterprise", "saas", "active", "production", "IT Service Lead", "admin@cmdb.local", "IT Helpdesk", "Corporate IT", "Cloud (Microsoft)", "Microsoft", None, Some("m365-tenant-id"), Some("E3"), "high", "high", "high", "confidential", "A.5.23", Some(today + Duration::days(60)), json!({"seats": 180, "dlp_enabled": true}), vec!["saas", "email", "collaboration"]),
        ("END-LAP-01", "Executive MacBook Pro M3", "endpoint", "active", "production", "Finance Director", "admin@cmdb.local", "Endpoint Ops", "Executive", "HQ Bandung", "Apple", Some("10.50.4.22"), Some("mbp-exec-01"), Some("macOS 15"), "critical", "high", "medium", "restricted", "A.8.1", Some(today + Duration::days(14)), json!({"mdm": "enrolled", "disk_encryption": "FileVault"}), vec!["endpoint", "executive", "encrypted"]),
    ];

    let mut ids = std::collections::HashMap::new();
    for ci in cis {
        let id = Uuid::new_v4();
        ids.insert(ci.0.to_string(), id);
        let tags: Vec<String> = ci.21.iter().map(|s| s.to_string()).collect();
        sqlx::query(
            r#"
            INSERT INTO configuration_items (
                id, ci_code, name, ci_type, status, environment, owner_name, owner_email,
                custodian_name, department, location, vendor, ip_address, hostname, version,
                confidentiality, integrity, availability, data_classification, iso_control_ref,
                review_due_date, description, attributes, tags, created_by, updated_by
            ) VALUES (
                $1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,$22,$23,$24,$25,$25
            )
            "#,
        )
        .bind(id)
        .bind(ci.0)
        .bind(ci.1)
        .bind(ci.2)
        .bind(ci.3)
        .bind(ci.4)
        .bind(ci.5)
        .bind(ci.6)
        .bind(ci.7)
        .bind(ci.8)
        .bind(ci.9)
        .bind(ci.10)
        .bind(ci.11)
        .bind(ci.12)
        .bind(ci.13)
        .bind(ci.14)
        .bind(ci.15)
        .bind(ci.16)
        .bind(ci.17)
        .bind(ci.18)
        .bind(ci.19)
        .bind(format!("Aset produksi {} terkelola dalam ruang lingkup ISO/IEC 27001:2022.", ci.1))
        .bind(ci.20)
        .bind(tags)
        .bind(admin_id)
        .execute(pool)
        .await?;
    }

    let rels = vec![
        ("APP-ERP-01", "SRV-APP-01", "runs_on", "Primary instance"),
        ("APP-ERP-01", "SRV-APP-02", "runs_on", "Secondary HA instance"),
        ("APP-ERP-01", "DB-PG-01", "depends_on", "Database transaksi utama"),
        ("SRV-APP-01", "NET-FW-01", "connects_to", "Ingress/egress terproteksi"),
        ("SRV-APP-02", "NET-FW-01", "connects_to", "Ingress/egress terproteksi"),
        ("DB-PG-01", "NET-FW-01", "connects_to", "Segmentasi VLAN DB"),
        ("END-LAP-01", "SAAS-M365", "uses", "Akses email dan dokumen"),
        ("END-LAP-01", "APP-ERP-01", "uses", "Persetujuan anggaran via VPN"),
    ];

    for (src, dst, rel_type, notes) in rels {
        sqlx::query(
            r#"
            INSERT INTO ci_relationships (source_ci_id, target_ci_id, relationship_type, notes, created_by)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(ids[src])
        .bind(ids[dst])
        .bind(rel_type)
        .bind(notes)
        .bind(ops_id)
        .execute(pool)
        .await?;
    }

    let rfc_id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO change_requests (
            id, rfc_number, title, description, change_type, status, risk_level,
            implementation_plan, rollback_plan, scheduled_start, scheduled_end, requested_by
        ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)
        "#,
    )
    .bind(rfc_id)
    .bind("RFC-2026-0001")
    .bind("Upgrade PostgreSQL 15.8 ke Minor Patch Terbaru")
    .bind("Patch keamanan kuartalan pada cluster utama ERP")
    .bind("normal")
    .bind("pending_approval")
    .bind("high")
    .bind("Snapshot VM + pg_dumpall, jalankan upgrade pada maintenance window.")
    .bind("Restore snapshot DB-PG-01 jika smoke test ERP gagal dalam 15 menit.")
    .bind(Utc::now() + Duration::days(3))
    .bind(Utc::now() + Duration::days(3) + Duration::hours(2))
    .bind(ops_id)
    .execute(pool)
    .await?;

    sqlx::query(
        "INSERT INTO change_request_cis (change_request_id, ci_id, impact_role) VALUES ($1, $2, 'primary'), ($1, $3, 'downstream')",
    )
    .bind(rfc_id)
    .bind(ids["DB-PG-01"])
    .bind(ids["APP-ERP-01"])
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO audit_logs (actor_id, actor_email, action, entity_type, entity_id, details)
        VALUES ($1, 'admin@cmdb.local', 'SYSTEM_SEED', 'system', 'init', $2)
        "#,
    )
    .bind(admin_id)
    .bind(json!({"seeded_cis": 7, "seeded_relationships": 8}))
    .execute(pool)
    .await?;

    Ok(())
}
