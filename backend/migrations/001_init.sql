-- Sentinel CMDB Schema (PostgreSQL 15+)
-- Supports: CI Inventory, Dependency Graph, ISO 27001 CIA & Lifecycle,
--           Change Management (RFC), CI History, Immutable Audit Logs, RBAC.

CREATE EXTENSION IF NOT EXISTS "pgcrypto";

-- ============================================================
-- 1. USERS & RBAC
-- ============================================================
CREATE TABLE IF NOT EXISTS users (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email         TEXT NOT NULL UNIQUE,
    full_name     TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    role          TEXT NOT NULL CHECK (role IN ('admin', 'editor', 'viewer')),
    department    TEXT,
    is_active     BOOLEAN NOT NULL DEFAULT TRUE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ============================================================
-- 2. CONFIGURATION ITEMS (CI) + ISO 27001 METADATA
-- ============================================================
CREATE TABLE IF NOT EXISTS configuration_items (
    id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    ci_code           TEXT NOT NULL UNIQUE,
    name              TEXT NOT NULL,
    ci_type           TEXT NOT NULL CHECK (ci_type IN ('server', 'application', 'network', 'saas', 'endpoint', 'database')),
    status            TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('planned', 'active', 'maintenance', 'deprecated', 'retired')),
    environment       TEXT NOT NULL DEFAULT 'production' CHECK (environment IN ('production', 'staging', 'development', 'dr')),
    owner_name        TEXT NOT NULL,
    owner_email       TEXT,
    custodian_name    TEXT,
    department        TEXT,
    location          TEXT,
    vendor            TEXT,
    ip_address        TEXT,
    hostname          TEXT,
    version           TEXT,
    -- ISO/IEC 27001:2022 Annex A.5.9 / A.5.12 classification
    confidentiality   TEXT NOT NULL DEFAULT 'medium' CHECK (confidentiality IN ('low', 'medium', 'high', 'critical')),
    integrity         TEXT NOT NULL DEFAULT 'medium' CHECK (integrity IN ('low', 'medium', 'high', 'critical')),
    availability      TEXT NOT NULL DEFAULT 'medium' CHECK (availability IN ('low', 'medium', 'high', 'critical')),
    data_classification TEXT NOT NULL DEFAULT 'internal' CHECK (data_classification IN ('public', 'internal', 'confidential', 'restricted')),
    criticality_score SMALLINT GENERATED ALWAYS AS (
        (CASE confidentiality WHEN 'low' THEN 1 WHEN 'medium' THEN 2 WHEN 'high' THEN 3 ELSE 4 END) +
        (CASE integrity       WHEN 'low' THEN 1 WHEN 'medium' THEN 2 WHEN 'high' THEN 3 ELSE 4 END) +
        (CASE availability    WHEN 'low' THEN 1 WHEN 'medium' THEN 2 WHEN 'high' THEN 3 ELSE 4 END)
    ) STORED,
    iso_control_ref   TEXT DEFAULT 'A.5.9',
    review_due_date   DATE,
    warranty_expiry   DATE,
    description       TEXT,
    attributes        JSONB NOT NULL DEFAULT '{}'::jsonb,
    tags              TEXT[] NOT NULL DEFAULT ARRAY[]::TEXT[],
    created_by        UUID REFERENCES users(id) ON DELETE SET NULL,
    updated_by        UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_ci_type ON configuration_items(ci_type);
CREATE INDEX IF NOT EXISTS idx_ci_status ON configuration_items(status);
CREATE INDEX IF NOT EXISTS idx_ci_env ON configuration_items(environment);
CREATE INDEX IF NOT EXISTS idx_ci_review_due ON configuration_items(review_due_date);
CREATE INDEX IF NOT EXISTS idx_ci_attributes ON configuration_items USING GIN (attributes);

-- ============================================================
-- 3. CI RELATIONSHIPS (DEPENDENCY GRAPH)
-- ============================================================
CREATE TABLE IF NOT EXISTS ci_relationships (
    id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    source_ci_id      UUID NOT NULL REFERENCES configuration_items(id) ON DELETE CASCADE,
    target_ci_id      UUID NOT NULL REFERENCES configuration_items(id) ON DELETE CASCADE,
    relationship_type TEXT NOT NULL CHECK (relationship_type IN (
        'depends_on', 'runs_on', 'connects_to', 'uses', 'hosted_by', 'backs_up'
    )),
    notes             TEXT,
    created_by        UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (source_ci_id <> target_ci_id),
    UNIQUE (source_ci_id, target_ci_id, relationship_type)
);

CREATE INDEX IF NOT EXISTS idx_rel_source ON ci_relationships(source_ci_id);
CREATE INDEX IF NOT EXISTS idx_rel_target ON ci_relationships(target_ci_id);

-- ============================================================
-- 4. CI CHANGE HISTORY (AUTOMATIC VERSION SNAPSHOT)
-- ============================================================
CREATE TABLE IF NOT EXISTS ci_history (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    ci_id           UUID NOT NULL REFERENCES configuration_items(id) ON DELETE CASCADE,
    changed_by      UUID REFERENCES users(id) ON DELETE SET NULL,
    change_type     TEXT NOT NULL CHECK (change_type IN ('created', 'updated', 'deleted', 'imported')),
    previous_state  JSONB,
    new_state       JSONB,
    summary         TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_ci_history_ci_id ON ci_history(ci_id, created_at DESC);

-- ============================================================
-- 5. CHANGE MANAGEMENT (RFC / TICKETING)
-- ============================================================
CREATE TABLE IF NOT EXISTS change_requests (
    id               UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    rfc_number       TEXT NOT NULL UNIQUE,
    title            TEXT NOT NULL,
    description      TEXT,
    change_type      TEXT NOT NULL DEFAULT 'normal' CHECK (change_type IN ('standard', 'normal', 'emergency')),
    status           TEXT NOT NULL DEFAULT 'draft' CHECK (status IN (
        'draft', 'pending_approval', 'approved', 'in_progress', 'completed', 'rejected', 'rolled_back'
    )),
    risk_level       TEXT NOT NULL DEFAULT 'medium' CHECK (risk_level IN ('low', 'medium', 'high', 'critical')),
    implementation_plan TEXT,
    rollback_plan    TEXT,
    scheduled_start  TIMESTAMPTZ,
    scheduled_end    TIMESTAMPTZ,
    requested_by     UUID REFERENCES users(id) ON DELETE SET NULL,
    approved_by      UUID REFERENCES users(id) ON DELETE SET NULL,
    approved_at      TIMESTAMPTZ,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS change_request_cis (
    change_request_id UUID NOT NULL REFERENCES change_requests(id) ON DELETE CASCADE,
    ci_id             UUID NOT NULL REFERENCES configuration_items(id) ON DELETE CASCADE,
    impact_role       TEXT NOT NULL DEFAULT 'primary' CHECK (impact_role IN ('primary', 'downstream', 'upstream')),
    PRIMARY KEY (change_request_id, ci_id)
);

-- ============================================================
-- 6. IMMUTABLE AUDIT LOGS (ISO 27001 A.8.15)
-- ============================================================
CREATE TABLE IF NOT EXISTS audit_logs (
    id           BIGSERIAL PRIMARY KEY,
    actor_id     UUID REFERENCES users(id) ON DELETE SET NULL,
    actor_email  TEXT,
    action       TEXT NOT NULL,
    entity_type  TEXT NOT NULL,
    entity_id    TEXT,
    details      JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_audit_created_at ON audit_logs(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_audit_entity ON audit_logs(entity_type, entity_id);

-- Prevent accidental mutation or deletion of audit logs
CREATE OR REPLACE FUNCTION prevent_audit_log_mutation()
RETURNS TRIGGER AS $$
BEGIN
    RAISE EXCEPTION 'audit_logs is append-only (ISO 27001 A.8.15)';
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS trg_audit_logs_immutable ON audit_logs;
CREATE TRIGGER trg_audit_logs_immutable
BEFORE UPDATE OR DELETE ON audit_logs
FOR EACH ROW EXECUTE FUNCTION prevent_audit_log_mutation();
