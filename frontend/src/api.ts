import type {
  AuditLog,
  ChangeRequest,
  CiRelationship,
  ConfigurationItem,
  DashboardSummary,
  ImpactNode,
  User,
} from './types';

const TOKEN_KEY = 'sentinel_cmdb_token';

export function getToken(): string | null {
  return localStorage.getItem(TOKEN_KEY);
}

export function setToken(token: string | null) {
  if (token) {
    localStorage.setItem(TOKEN_KEY, token);
  } else {
    localStorage.removeItem(TOKEN_KEY);
  }
}

async function request<T>(path: string, options: RequestInit = {}): Promise<T> {
  const token = getToken();
  const headers: Record<string, string> = {
    ...(options.headers as Record<string, string>),
  };
  if (!(options.body instanceof FormData) && typeof options.body === 'string' && !headers['Content-Type']) {
    headers['Content-Type'] = 'application/json';
  }
  if (token) {
    headers['Authorization'] = `Bearer ${token}`;
  }

  const res = await fetch(`/api${path}`, { ...options, headers });
  if (!res.ok) {
    let msg = `HTTP ${res.status}`;
    try {
      const data = await res.json();
      msg = data.error || msg;
    } catch {
      // ignore json parse error
    }
    throw new Error(msg);
  }
  if (res.status === 204) return undefined as T;
  return res.json() as Promise<T>;
}

export const api = {
  login: (email: string, password: string) =>
    request<{ token: string; user: User }>('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ email, password }),
    }),
  me: () => request<User>('/auth/me'),
  dashboard: () => request<DashboardSummary>('/dashboard/summary'),
  listCis: (params: Record<string, string> = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== '')
    ).toString();
    return request<ConfigurationItem[]>(`/cis${qs ? `?${qs}` : ''}`);
  },
  createCi: (payload: Partial<ConfigurationItem>) =>
    request<ConfigurationItem>('/cis', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  updateCi: (id: string, payload: Partial<ConfigurationItem>) =>
    request<ConfigurationItem>(`/cis/${id}`, {
      method: 'PUT',
      body: JSON.stringify(payload),
    }),
  deleteCi: (id: string) =>
    request<void>(`/cis/${id}`, { method: 'DELETE' }),
  listRelationships: () => request<CiRelationship[]>('/relationships'),
  createRelationship: (payload: {
    source_ci_id: string;
    target_ci_id: string;
    relationship_type: string;
    notes?: string;
  }) =>
    request<CiRelationship>('/relationships', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  deleteRelationship: (id: string) =>
    request<void>(`/relationships/${id}`, { method: 'DELETE' }),
  impactAnalysis: (ciId: string) =>
    request<ImpactNode[]>(`/cis/${ciId}/impact`),
  listChanges: () => request<ChangeRequest[]>('/changes'),
  createChange: (payload: {
    title: string;
    description?: string;
    change_type: string;
    risk_level: string;
    implementation_plan?: string;
    rollback_plan?: string;
    ci_ids: string[];
  }) =>
    request<ChangeRequest>('/changes', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  updateChangeStatus: (id: string, status: string) =>
    request<ChangeRequest>(`/changes/${id}/status`, {
      method: 'PATCH',
      body: JSON.stringify({ status }),
    }),
  listAudits: () => request<AuditLog[]>('/audit-logs?limit=100'),
  listUsers: () => request<User[]>('/users'),
  createUser: (payload: {
    email: string;
    full_name: string;
    password: string;
    role: string;
    department?: string;
  }) =>
    request<User>('/users', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  exportCsv: async () => {
    const token = getToken();
    const res = await fetch('/api/export/cis.csv', {
      headers: token ? { Authorization: `Bearer ${token}` } : {},
    });
    if (!res.ok) throw new Error('Gagal export CSV');
    const blob = await res.blob();
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = 'sentinel-cmdb-cis.csv';
    a.click();
    URL.revokeObjectURL(url);
  },
  importCsv: async (csvText: string) => {
    return request<{ imported: number; failed: string[] }>('/import/cis.csv', {
      method: 'POST',
      headers: { 'Content-Type': 'text/plain' },
      body: csvText,
    });
  },
};
