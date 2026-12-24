export type Role = 'admin' | 'editor' | 'viewer';

export interface User {
  id: string;
  email: string;
  full_name: string;
  role: Role;
  department?: string | null;
  is_active: boolean;
  created_at: string;
}

export interface ConfigurationItem {
  id: string;
  ci_code: string;
  name: string;
  ci_type: 'server' | 'application' | 'network' | 'saas' | 'endpoint' | 'database';
  status: 'planned' | 'active' | 'maintenance' | 'deprecated' | 'retired';
  environment: 'production' | 'staging' | 'development' | 'dr';
  owner_name: string;
  owner_email?: string | null;
  custodian_name?: string | null;
  department?: string | null;
  location?: string | null;
  vendor?: string | null;
  ip_address?: string | null;
  hostname?: string | null;
  version?: string | null;
  confidentiality: 'low' | 'medium' | 'high' | 'critical';
  integrity: 'low' | 'medium' | 'high' | 'critical';
  availability: 'low' | 'medium' | 'high' | 'critical';
  data_classification: 'public' | 'internal' | 'confidential' | 'restricted';
  criticality_score: number;
  iso_control_ref?: string | null;
  review_due_date?: string | null;
  warranty_expiry?: string | null;
  description?: string | null;
  attributes: Record<string, unknown>;
  tags: string[];
  created_at: string;
  updated_at: string;
}

export interface CiRelationship {
  id: string;
  source_ci_id: string;
  source_code: string;
  source_name: string;
  source_type: string;
  target_ci_id: string;
  target_code: string;
  target_name: string;
  target_type: string;
  relationship_type: string;
  notes?: string | null;
  created_at: string;
}

export interface ImpactNode {
  ci_id: string;
  ci_code: string;
  name: string;
  ci_type: string;
  status: string;
  criticality_score: number;
  depth: number;
  direction: 'upstream' | 'downstream';
  relationship_type: string;
}

export interface ChangeRequest {
  id: string;
  rfc_number: string;
  title: string;
  description?: string | null;
  change_type: 'standard' | 'normal' | 'emergency';
  status: string;
  risk_level: 'low' | 'medium' | 'high' | 'critical';
  implementation_plan?: string | null;
  rollback_plan?: string | null;
  scheduled_start?: string | null;
  scheduled_end?: string | null;
  requested_by_email?: string | null;
  approved_by_email?: string | null;
  approved_at?: string | null;
  affected_cis: string[];
  created_at: string;
  updated_at: string;
}

export interface AuditLog {
  id: number;
  actor_email?: string | null;
  action: string;
  entity_type: string;
  entity_id?: string | null;
  details: Record<string, unknown>;
  created_at: string;
}

export interface DashboardSummary {
  total_cis: number;
  active_cis: number;
  critical_cis: number;
  relationships_count: number;
  open_changes_count: number;
  iso_reviews_due_30d: number;
  by_type: { key: string; count: number }[];
  by_status: { key: string; count: number }[];
  by_classification: { key: string; count: number }[];
  recent_audits: AuditLog[];
}
