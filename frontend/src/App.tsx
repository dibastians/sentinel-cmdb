import React, { useEffect, useState } from 'react';
import {
  Activity,
  Database,
  Download,
  GitBranch,
  LayoutDashboard,
  LogOut,
  Plus,
  ShieldCheck,
  Trash2,
  Upload,
  Users,
  Wrench,
} from 'lucide-react';
import { api, getToken, setToken } from './api';
import DependencyGraph from './components/DependencyGraph';
import type {
  AuditLog,
  ChangeRequest,
  CiRelationship,
  ConfigurationItem,
  DashboardSummary,
  ImpactNode,
  User,
} from './types';

type Tab = 'dashboard' | 'cis' | 'graph' | 'iso' | 'changes' | 'audit' | 'users';

export default function App() {
  const [user, setUser] = useState<User | null>(null);
  const [loadingAuth, setLoadingAuth] = useState(true);
  const [loginEmail, setLoginEmail] = useState('admin@cmdb.local');
  const [loginPassword, setLoginPassword] = useState('ChangeMeAdmin!123');
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const [tab, setTab] = useState<Tab>('dashboard');
  const [summary, setSummary] = useState<DashboardSummary | null>(null);
  const [cis, setCis] = useState<ConfigurationItem[]>([]);
  const [relationships, setRelationships] = useState<CiRelationship[]>([]);
  const [changes, setChanges] = useState<ChangeRequest[]>([]);
  const [audits, setAudits] = useState<AuditLog[]>([]);
  const [users, setUsers] = useState<User[]>([]);

  // Filters
  const [searchQ, setSearchQ] = useState('');
  const [filterType, setFilterType] = useState('');
  const [filterStatus, setFilterStatus] = useState('');

  // Impact Analysis
  const [selectedCiForImpact, setSelectedCiForImpact] = useState<string>('');
  const [impactNodes, setImpactNodes] = useState<ImpactNode[]>([]);

  // Modals
  const [showCiModal, setShowCiModal] = useState(false);
  const [showRelModal, setShowRelModal] = useState(false);
  const [showRfcModal, setShowRfcModal] = useState(false);
  const [showUserModal, setShowUserModal] = useState(false);

  // Forms
  const [ciForm, setCiForm] = useState({
    ci_code: '',
    name: '',
    ci_type: 'server' as ConfigurationItem['ci_type'],
    status: 'active' as ConfigurationItem['status'],
    environment: 'production' as ConfigurationItem['environment'],
    owner_name: '',
    owner_email: '',
    department: '',
    location: '',
    ip_address: '',
    hostname: '',
    confidentiality: 'high' as ConfigurationItem['confidentiality'],
    integrity: 'high' as ConfigurationItem['integrity'],
    availability: 'medium' as ConfigurationItem['availability'],
    data_classification: 'confidential' as ConfigurationItem['data_classification'],
    iso_control_ref: 'A.5.9',
    review_due_date: '',
  });
  const [relForm, setRelForm] = useState({
    source_ci_id: '',
    target_ci_id: '',
    relationship_type: 'depends_on',
    notes: '',
  });
  const [rfcForm, setRfcForm] = useState({
    title: '',
    description: '',
    change_type: 'normal',
    risk_level: 'medium',
    implementation_plan: '',
    rollback_plan: '',
    ci_ids: [] as string[],
  });
  const [userForm, setUserForm] = useState({
    email: '',
    full_name: '',
    password: '',
    role: 'editor',
    department: '',
  });

  const canEdit = user?.role === 'admin' || user?.role === 'editor';
  const isAdmin = user?.role === 'admin';

  useEffect(() => {
    const token = getToken();
    if (!token) {
      setLoadingAuth(false);
      return;
    }
    api
      .me()
      .then((u) => setUser(u))
      .catch(() => setToken(null))
      .finally(() => setLoadingAuth(false));
  }, []);

  const refreshAll = async (activeUser: User | null = user) => {
    if (!activeUser) return;
    try {
      const [s, ciList, relList, chList, auditList] = await Promise.all([
        api.dashboard(),
        api.listCis({ q: searchQ, ci_type: filterType, status: filterStatus }),
        api.listRelationships(),
        api.listChanges(),
        api.listAudits(),
      ]);
      setSummary(s);
      setCis(ciList);
      setRelationships(relList);
      setChanges(chList);
      setAudits(auditList);
      if (activeUser.role === 'admin') {
        const uList = await api.listUsers();
        setUsers(uList);
      }
      if (!selectedCiForImpact && ciList.length > 0) {
        setSelectedCiForImpact(ciList[0].id);
      }
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Gagal memuat data');
    }
  };

  useEffect(() => {
    if (user) {
      refreshAll(user);
    }
  }, [user, filterType, filterStatus]);

  useEffect(() => {
    if (user && selectedCiForImpact) {
      api
        .impactAnalysis(selectedCiForImpact)
        .then(setImpactNodes)
        .catch(() => setImpactNodes([]));
    }
  }, [user, selectedCiForImpact, relationships]);

  const handleLogin = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    try {
      const res = await api.login(loginEmail, loginPassword);
      setToken(res.token);
      setUser(res.user);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Login gagal');
    }
  };

  const handleLogout = () => {
    setToken(null);
    setUser(null);
  };

  const flashNotice = (msg: string) => {
    setNotice(msg);
    setTimeout(() => setNotice(null), 3500);
  };

  const handleCreateCi = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    try {
      await api.createCi({
        ...ciForm,
        review_due_date: ciForm.review_due_date || null,
        owner_email: ciForm.owner_email || null,
        department: ciForm.department || null,
        location: ciForm.location || null,
        ip_address: ciForm.ip_address || null,
        hostname: ciForm.hostname || null,
        attributes: {},
        tags: [],
      });
      setShowCiModal(false);
      flashNotice(`CI ${ciForm.ci_code.toUpperCase()} berhasil dibuat.`);
      refreshAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Gagal membuat CI');
    }
  };

  const handleDeleteCi = async (id: string, code: string) => {
    if (!confirm(`Hapus CI ${code}?`)) return;
    try {
      await api.deleteCi(id);
      flashNotice(`CI ${code} dihapus.`);
      refreshAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Gagal menghapus CI');
    }
  };

  const handleCreateRel = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await api.createRelationship(relForm);
      setShowRelModal(false);
      flashNotice('Relasi dependency berhasil ditambahkan.');
      refreshAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Gagal membuat relasi');
    }
  };

  const handleCreateRfc = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await api.createChange(rfcForm);
      setShowRfcModal(false);
      flashNotice('Change Request (RFC) berhasil dibuat.');
      refreshAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Gagal membuat RFC');
    }
  };

  const handleRfcStatus = async (id: string, status: string) => {
    try {
      await api.updateChangeStatus(id, status);
      flashNotice(`Status RFC diubah menjadi ${status}.`);
      refreshAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Gagal mengubah status RFC');
    }
  };

  const handleImportCsv = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const text = await file.text();
    try {
      const res = await api.importCsv(text);
      flashNotice(`Import CSV selesai: ${res.imported} berhasil, ${res.failed.length} gagal.`);
      refreshAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Import CSV gagal');
    }
    e.target.value = '';
  };

  const handleCreateUser = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await api.createUser(userForm);
      setShowUserModal(false);
      flashNotice(`User ${userForm.email} berhasil ditambahkan.`);
      refreshAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Gagal menambah user');
    }
  };

  if (loadingAuth) {
    return <div className="login-shell">Memuat Sentinel CMDB...</div>;
  }

  if (!user) {
    return (
      <div className="login-shell">
        <form className="login-card" onSubmit={handleLogin}>
          <h1>Sentinel CMDB</h1>
          <p>Configuration Management Database · Rust + PostgreSQL 15 · ISO/IEC 27001:2022</p>
          {error && <div className="alert-error">{error}</div>}
          <div className="field">
            <label>Email</label>
            <input value={loginEmail} onChange={(e) => setLoginEmail(e.target.value)} required />
          </div>
          <div className="field">
            <label>Password</label>
            <input
              type="password"
              value={loginPassword}
              onChange={(e) => setLoginPassword(e.target.value)}
              required
            />
          </div>
          <button className="btn btn-primary" style={{ width: '100%', justifyContent: 'center' }}>
            Masuk
          </button>
          <p style={{ marginTop: 18, marginBottom: 0, fontSize: 11.5 }}>
            Default seed: <code>admin@cmdb.local</code> / <code>ops@cmdb.local</code> / <code>auditor@cmdb.local</code>
          </p>
        </form>
      </div>
    );
  }

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <Database size={22} color="#60a5fa" />
          <div>
            <strong>Sentinel CMDB</strong>
            <span>ISO 27001 · RBAC</span>
          </div>
        </div>
        <button className={`nav-btn ${tab === 'dashboard' ? 'active' : ''}`} onClick={() => setTab('dashboard')}>
          <LayoutDashboard size={16} /> Dashboard
        </button>
        <button className={`nav-btn ${tab === 'cis' ? 'active' : ''}`} onClick={() => setTab('cis')}>
          <Database size={16} /> Inventaris CI
        </button>
        <button className={`nav-btn ${tab === 'graph' ? 'active' : ''}`} onClick={() => setTab('graph')}>
          <GitBranch size={16} /> Dependency & Impact
        </button>
        <button className={`nav-btn ${tab === 'iso' ? 'active' : ''}`} onClick={() => setTab('iso')}>
          <ShieldCheck size={16} /> ISO 27001 Register
        </button>
        <button className={`nav-btn ${tab === 'changes' ? 'active' : ''}`} onClick={() => setTab('changes')}>
          <Wrench size={16} /> Change Mgmt (RFC)
        </button>
        <button className={`nav-btn ${tab === 'audit' ? 'active' : ''}`} onClick={() => setTab('audit')}>
          <Activity size={16} /> Audit Logs
        </button>
        {isAdmin && (
          <button className={`nav-btn ${tab === 'users' ? 'active' : ''}`} onClick={() => setTab('users')}>
            <Users size={16} /> User & RBAC
          </button>
        )}

        <div className="sidebar-footer">
          <div className="user-pill">
            <div className="name">{user.full_name}</div>
            <div className="role">{user.role}</div>
          </div>
          <button className="nav-btn" onClick={handleLogout}>
            <LogOut size={16} /> Keluar
          </button>
        </div>
      </aside>

      <main className="main">
        {error && <div className="alert-error">{error}</div>}
        {notice && <div className="alert-ok">{notice}</div>}

        {tab === 'dashboard' && summary && (
          <>
            <div className="page-header">
              <div>
                <h2>Dashboard Ringkasan</h2>
                <p>Kondisi inventaris CI, relasi dependensi, RFC aktif, dan kepatuhan review ISO 27001.</p>
              </div>
              <button className="btn" onClick={() => api.exportCsv()}>
                <Download size={15} /> Export CSV
              </button>
            </div>
            <div className="grid-kpi">
              <div className="card">
                <div className="kpi-label">Total CI</div>
                <div className="kpi-value">{summary.total_cis}</div>
                <div className="kpi-sub">{summary.active_cis} berstatus active</div>
              </div>
              <div className="card">
                <div className="kpi-label">CI Kritis (Skor ≥ 10)</div>
                <div className="kpi-value" style={{ color: '#fca5a5' }}>{summary.critical_cis}</div>
                <div className="kpi-sub">Berdasarkan CIA Triad</div>
              </div>
              <div className="card">
                <div className="kpi-label">Relasi Dependency</div>
                <div className="kpi-value">{summary.relationships_count}</div>
                <div className="kpi-sub">Edge aktif di graph</div>
              </div>
              <div className="card">
                <div className="kpi-label">RFC Terbuka</div>
                <div className="kpi-value" style={{ color: '#fcd34d' }}>{summary.open_changes_count}</div>
                <div className="kpi-sub">Draft / Pending / Active</div>
              </div>
              <div className="card">
                <div className="kpi-label">Review ISO ≤ 30 Hari</div>
                <div className="kpi-value" style={{ color: '#93c5fd' }}>{summary.iso_reviews_due_30d}</div>
                <div className="kpi-sub">Annex A.5.9 due date</div>
              </div>
            </div>

            <div className="grid-2">
              <div className="card">
                <h3 style={{ marginTop: 0 }}>Distribusi Tipe CI</h3>
                {summary.by_type.map((b) => (
                  <div className="bar-row" key={b.key}>
                    <span className="bar-label">{b.key}</span>
                    <div className="bar-track">
                      <div className="bar-fill" style={{ width: `${(b.count / Math.max(summary.total_cis, 1)) * 100}%` }} />
                    </div>
                    <span>{b.count}</span>
                  </div>
                ))}
              </div>
              <div className="card">
                <h3 style={{ marginTop: 0 }}>Klasifikasi Data (ISO 27001)</h3>
                {summary.by_classification.map((b) => (
                  <div className="bar-row" key={b.key}>
                    <span className="bar-label">{b.key}</span>
                    <div className="bar-track">
                      <div className="bar-fill" style={{ width: `${(b.count / Math.max(summary.total_cis, 1)) * 100}%` }} />
                    </div>
                    <span>{b.count}</span>
                  </div>
                ))}
              </div>
            </div>

            <div className="card table-wrap">
              <h3 style={{ marginTop: 0 }}>Aktivitas Audit Terbaru</h3>
              <table>
                <thead>
                  <tr><th>Waktu</th><th>Aktor</th><th>Aksi</th><th>Entitas</th></tr>
                </thead>
                <tbody>
                  {summary.recent_audits.map((a) => (
                    <tr key={a.id}>
                      <td>{new Date(a.created_at).toLocaleString('id-ID')}</td>
                      <td>{a.actor_email || 'system'}</td>
                      <td><code>{a.action}</code></td>
                      <td>{a.entity_type}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </>
        )}

        {tab === 'cis' && (
          <>
            <div className="page-header">
              <div>
                <h2>Inventaris Configuration Items</h2>
                <p>Kelola server, aplikasi, jaringan, SaaS, endpoint, dan database.</p>
              </div>
              <div style={{ display: 'flex', gap: 8 }}>
                <button className="btn" onClick={() => api.exportCsv()}>
                  <Download size={15} /> Export CSV
                </button>
                {canEdit && (
                  <label className="btn">
                    <Upload size={15} /> Import CSV
                    <input type="file" accept=".csv" hidden onChange={handleImportCsv} />
                  </label>
                )}
                {canEdit && (
                  <button className="btn btn-primary" onClick={() => setShowCiModal(true)}>
                    <Plus size={15} /> Tambah CI
                  </button>
                )}
              </div>
            </div>

            <div className="toolbar">
              <input
                placeholder="Cari kode, nama, owner, hostname, IP..."
                value={searchQ}
                onChange={(e) => setSearchQ(e.target.value)}
                onKeyDown={(e) => e.key === 'Enter' && refreshAll()}
                style={{ minWidth: 260 }}
              />
              <select value={filterType} onChange={(e) => setFilterType(e.target.value)}>
                <option value="">Semua Tipe</option>
                <option value="server">Server</option>
                <option value="application">Application</option>
                <option value="network">Network</option>
                <option value="database">Database</option>
                <option value="saas">SaaS</option>
                <option value="endpoint">Endpoint</option>
              </select>
              <select value={filterStatus} onChange={(e) => setFilterStatus(e.target.value)}>
                <option value="">Semua Status</option>
                <option value="planned">Planned</option>
                <option value="active">Active</option>
                <option value="maintenance">Maintenance</option>
                <option value="deprecated">Deprecated</option>
                <option value="retired">Retired</option>
              </select>
              <button className="btn" onClick={() => refreshAll()}>Cari</button>
            </div>

            <div className="card table-wrap">
              <table>
                <thead>
                  <tr>
                    <th>Kode</th><th>Nama</th><th>Tipe</th><th>Status</th><th>Env</th>
                    <th>Owner</th><th>Klasifikasi</th><th>Skor CIA</th><th>Aksi</th>
                  </tr>
                </thead>
                <tbody>
                  {cis.map((ci) => (
                    <tr key={ci.id}>
                      <td><code>{ci.ci_code}</code></td>
                      <td>{ci.name}</td>
                      <td style={{ textTransform: 'capitalize' }}>{ci.ci_type}</td>
                      <td><span className={`badge badge-${ci.status}`}>{ci.status}</span></td>
                      <td>{ci.environment}</td>
                      <td>{ci.owner_name}</td>
                      <td><span className={`badge badge-${ci.data_classification}`}>{ci.data_classification}</span></td>
                      <td><strong>{ci.criticality_score}/12</strong></td>
                      <td>
                        <div style={{ display: 'flex', gap: 6 }}>
                          <button
                            className="btn btn-sm"
                            onClick={() => {
                              setSelectedCiForImpact(ci.id);
                              setTab('graph');
                            }}
                          >
                            Impact
                          </button>
                          {isAdmin && (
                            <button className="btn btn-danger btn-sm" onClick={() => handleDeleteCi(ci.id, ci.ci_code)}>
                              <Trash2 size={13} />
                            </button>
                          )}
                        </div>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </>
        )}

        {tab === 'graph' && (
          <>
            <div className="page-header">
              <div>
                <h2>Dependency Graph & Impact Analysis</h2>
                <p>Visualisasi relasi antar CI dan simulasi blast radius upstream/downstream.</p>
              </div>
              {canEdit && (
                <button className="btn btn-primary" onClick={() => setShowRelModal(true)}>
                  <Plus size={15} /> Tambah Relasi
                </button>
              )}
            </div>

            <DependencyGraph
              cis={cis}
              relationships={relationships}
              selectedCiId={selectedCiForImpact}
              onSelectCi={setSelectedCiForImpact}
            />

            <div className="grid-2">
              <div className="card table-wrap">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 10 }}>
                  <h3 style={{ margin: 0 }}>Analisis Impact</h3>
                  <select value={selectedCiForImpact} onChange={(e) => setSelectedCiForImpact(e.target.value)}>
                    {cis.map((ci) => (
                      <option key={ci.id} value={ci.id}>{ci.ci_code} — {ci.name}</option>
                    ))}
                  </select>
                </div>
                <table>
                  <thead>
                    <tr><th>Arah</th><th>CI</th><th>Relasi</th><th>Depth</th></tr>
                  </thead>
                  <tbody>
                    {impactNodes.map((n, idx) => (
                      <tr key={`${n.ci_id}-${idx}`}>
                        <td><span className={`badge ${n.direction === 'downstream' ? 'badge-high' : 'badge-confidential'}`}>{n.direction}</span></td>
                        <td><code>{n.ci_code}</code> {n.name}</td>
                        <td>{n.relationship_type}</td>
                        <td>H+{n.depth}</td>
                      </tr>
                    ))}
                    {impactNodes.length === 0 && (
                      <tr><td colSpan={4} style={{ color: 'var(--muted)' }}>Belum ada dependensi terhubung.</td></tr>
                    )}
                  </tbody>
                </table>
              </div>

              <div className="card table-wrap">
                <h3 style={{ marginTop: 0 }}>Daftar Relasi</h3>
                <table>
                  <thead>
                    <tr><th>Source</th><th>Relasi</th><th>Target</th></tr>
                  </thead>
                  <tbody>
                    {relationships.map((r) => (
                      <tr key={r.id}>
                        <td><code>{r.source_code}</code></td>
                        <td>{r.relationship_type}</td>
                        <td><code>{r.target_code}</code></td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>
          </>
        )}

        {tab === 'iso' && (
          <>
            <div className="page-header">
              <div>
                <h2>ISO/IEC 27001:2022 Asset Register</h2>
                <p>Matriks CIA Triad, owner/custodian, referensi Annex A, dan jadwal review.</p>
              </div>
            </div>
            <div className="card table-wrap">
              <table>
                <thead>
                  <tr>
                    <th>CI</th><th>Owner</th><th>Custodian</th><th>C</th><th>I</th><th>A</th>
                    <th>Klasifikasi</th><th>Annex A</th><th>Review Due</th>
                  </tr>
                </thead>
                <tbody>
                  {cis.map((ci) => (
                    <tr key={ci.id}>
                      <td><code>{ci.ci_code}</code> {ci.name}</td>
                      <td>{ci.owner_name}</td>
                      <td>{ci.custodian_name || '-'}</td>
                      <td><span className={`badge badge-${ci.confidentiality}`}>{ci.confidentiality}</span></td>
                      <td><span className={`badge badge-${ci.integrity}`}>{ci.integrity}</span></td>
                      <td><span className={`badge badge-${ci.availability}`}>{ci.availability}</span></td>
                      <td><span className={`badge badge-${ci.data_classification}`}>{ci.data_classification}</span></td>
                      <td><code>{ci.iso_control_ref || 'A.5.9'}</code></td>
                      <td>{ci.review_due_date || '-'}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </>
        )}

        {tab === 'changes' && (
          <>
            <div className="page-header">
              <div>
                <h2>Change Management (RFC)</h2>
                <p>Pengendalian perubahan dengan pemisahan tugas (Admin menyetujui RFC — ISO A.5.3).</p>
              </div>
              {canEdit && (
                <button className="btn btn-primary" onClick={() => setShowRfcModal(true)}>
                  <Plus size={15} /> Buat RFC
                </button>
              )}
            </div>
            <div className="card table-wrap">
              <table>
                <thead>
                  <tr>
                    <th>RFC</th><th>Judul</th><th>Tipe</th><th>Risiko</th><th>Status</th><th>CI Terdampak</th><th>Aksi</th>
                  </tr>
                </thead>
                <tbody>
                  {changes.map((c) => (
                    <tr key={c.id}>
                      <td><code>{c.rfc_number}</code></td>
                      <td>{c.title}</td>
                      <td>{c.change_type}</td>
                      <td><span className={`badge badge-${c.risk_level}`}>{c.risk_level}</span></td>
                      <td><span className={`badge badge-${c.status}`}>{c.status}</span></td>
                      <td>{c.affected_cis.join(', ') || '-'}</td>
                      <td>
                        <div style={{ display: 'flex', gap: 6 }}>
                          {isAdmin && c.status === 'pending_approval' && (
                            <>
                              <button className="btn btn-primary btn-sm" onClick={() => handleRfcStatus(c.id, 'approved')}>Approve</button>
                              <button className="btn btn-danger btn-sm" onClick={() => handleRfcStatus(c.id, 'rejected')}>Reject</button>
                            </>
                          )}
                          {canEdit && c.status === 'approved' && (
                            <button className="btn btn-sm" onClick={() => handleRfcStatus(c.id, 'completed')}>Complete</button>
                          )}
                        </div>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </>
        )}

        {tab === 'audit' && (
          <>
            <div className="page-header">
              <div>
                <h2>Immutable Audit Logs</h2>
                <p>Jejak audit append-only di PostgreSQL (trigger anti-UPDATE/DELETE — ISO A.8.15).</p>
              </div>
            </div>
            <div className="card table-wrap">
              <table>
                <thead>
                  <tr><th>ID</th><th>Waktu</th><th>Aktor</th><th>Aksi</th><th>Entitas</th><th>Detail</th></tr>
                </thead>
                <tbody>
                  {audits.map((a) => (
                    <tr key={a.id}>
                      <td>#{a.id}</td>
                      <td>{new Date(a.created_at).toLocaleString('id-ID')}</td>
                      <td>{a.actor_email || 'system'}</td>
                      <td><code>{a.action}</code></td>
                      <td>{a.entity_type}</td>
                      <td><code>{JSON.stringify(a.details)}</code></td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </>
        )}

        {tab === 'users' && isAdmin && (
          <>
            <div className="page-header">
              <div>
                <h2>Manajemen User & RBAC</h2>
                <p>Kelola akun Admin, Editor (IT Ops), dan Viewer (Auditor).</p>
              </div>
              <button className="btn btn-primary" onClick={() => setShowUserModal(true)}>
                <Plus size={15} /> Tambah User
              </button>
            </div>
            <div className="card table-wrap">
              <table>
                <thead>
                  <tr><th>Nama</th><th>Email</th><th>Role</th><th>Departemen</th><th>Status</th></tr>
                </thead>
                <tbody>
                  {users.map((u) => (
                    <tr key={u.id}>
                      <td>{u.full_name}</td>
                      <td>{u.email}</td>
                      <td><span className="badge badge-confidential">{u.role}</span></td>
                      <td>{u.department || '-'}</td>
                      <td><span className={`badge ${u.is_active ? 'badge-active' : 'badge-rejected'}`}>{u.is_active ? 'active' : 'inactive'}</span></td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </>
        )}
      </main>

      {/* Modal Tambah CI */}
      {showCiModal && (
        <div className="modal-backdrop">
          <form className="modal" onSubmit={handleCreateCi}>
            <h3>Tambah Configuration Item</h3>
            <div className="form-grid">
              <div className="field"><label>Kode CI*</label><input required value={ciForm.ci_code} onChange={(e) => setCiForm({ ...ciForm, ci_code: e.target.value })} placeholder="SRV-WEB-01" /></div>
              <div className="field"><label>Nama CI*</label><input required value={ciForm.name} onChange={(e) => setCiForm({ ...ciForm, name: e.target.value })} /></div>
              <div className="field"><label>Tipe</label><select value={ciForm.ci_type} onChange={(e) => setCiForm({ ...ciForm, ci_type: e.target.value as ConfigurationItem['ci_type'] })}><option value="server">server</option><option value="application">application</option><option value="network">network</option><option value="database">database</option><option value="saas">saas</option><option value="endpoint">endpoint</option></select></div>
              <div className="field"><label>Environment</label><select value={ciForm.environment} onChange={(e) => setCiForm({ ...ciForm, environment: e.target.value as ConfigurationItem['environment'] })}><option value="production">production</option><option value="staging">staging</option><option value="development">development</option><option value="dr">dr</option></select></div>
              <div className="field"><label>Owner*</label><input required value={ciForm.owner_name} onChange={(e) => setCiForm({ ...ciForm, owner_name: e.target.value })} /></div>
              <div className="field"><label>Departemen</label><input value={ciForm.department} onChange={(e) => setCiForm({ ...ciForm, department: e.target.value })} /></div>
              <div className="field"><label>Confidentiality</label><select value={ciForm.confidentiality} onChange={(e) => setCiForm({ ...ciForm, confidentiality: e.target.value as ConfigurationItem['confidentiality'] })}><option value="low">low</option><option value="medium">medium</option><option value="high">high</option><option value="critical">critical</option></select></div>
              <div className="field"><label>Integrity</label><select value={ciForm.integrity} onChange={(e) => setCiForm({ ...ciForm, integrity: e.target.value as ConfigurationItem['integrity'] })}><option value="low">low</option><option value="medium">medium</option><option value="high">high</option><option value="critical">critical</option></select></div>
              <div className="field"><label>Availability</label><select value={ciForm.availability} onChange={(e) => setCiForm({ ...ciForm, availability: e.target.value as ConfigurationItem['availability'] })}><option value="low">low</option><option value="medium">medium</option><option value="high">high</option><option value="critical">critical</option></select></div>
              <div className="field"><label>Klasifikasi Data</label><select value={ciForm.data_classification} onChange={(e) => setCiForm({ ...ciForm, data_classification: e.target.value as ConfigurationItem['data_classification'] })}><option value="public">public</option><option value="internal">internal</option><option value="confidential">confidential</option><option value="restricted">restricted</option></select></div>
              <div className="field"><label>Ref Annex A</label><input value={ciForm.iso_control_ref} onChange={(e) => setCiForm({ ...ciForm, iso_control_ref: e.target.value })} /></div>
              <div className="field"><label>Review Due Date</label><input type="date" value={ciForm.review_due_date} onChange={(e) => setCiForm({ ...ciForm, review_due_date: e.target.value })} /></div>
            </div>
            <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 8, marginTop: 14 }}>
              <button type="button" className="btn" onClick={() => setShowCiModal(false)}>Batal</button>
              <button type="submit" className="btn btn-primary">Simpan</button>
            </div>
          </form>
        </div>
      )}

      {/* Modal Tambah Relasi */}
      {showRelModal && (
        <div className="modal-backdrop">
          <form className="modal" onSubmit={handleCreateRel}>
            <h3>Tambah Relasi Dependency</h3>
            <div className="field"><label>Source CI</label><select required value={relForm.source_ci_id} onChange={(e) => setRelForm({ ...relForm, source_ci_id: e.target.value })}><option value="">Pilih CI...</option>{cis.map((c) => <option key={c.id} value={c.id}>{c.ci_code} — {c.name}</option>)}</select></div>
            <div className="field"><label>Tipe Relasi</label><select value={relForm.relationship_type} onChange={(e) => setRelForm({ ...relForm, relationship_type: e.target.value })}><option value="depends_on">depends_on</option><option value="runs_on">runs_on</option><option value="connects_to">connects_to</option><option value="uses">uses</option><option value="hosted_by">hosted_by</option><option value="backs_up">backs_up</option></select></div>
            <div className="field"><label>Target CI</label><select required value={relForm.target_ci_id} onChange={(e) => setRelForm({ ...relForm, target_ci_id: e.target.value })}><option value="">Pilih CI...</option>{cis.map((c) => <option key={c.id} value={c.id}>{c.ci_code} — {c.name}</option>)}</select></div>
            <div className="field"><label>Catatan</label><input value={relForm.notes} onChange={(e) => setRelForm({ ...relForm, notes: e.target.value })} /></div>
            <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 8, marginTop: 14 }}>
              <button type="button" className="btn" onClick={() => setShowRelModal(false)}>Batal</button>
              <button type="submit" className="btn btn-primary">Simpan</button>
            </div>
          </form>
        </div>
      )}

      {/* Modal Buat RFC */}
      {showRfcModal && (
        <div className="modal-backdrop">
          <form className="modal" onSubmit={handleCreateRfc}>
            <h3>Buat Change Request (RFC)</h3>
            <div className="field"><label>Judul*</label><input required value={rfcForm.title} onChange={(e) => setRfcForm({ ...rfcForm, title: e.target.value })} /></div>
            <div className="form-grid">
              <div className="field"><label>Tipe</label><select value={rfcForm.change_type} onChange={(e) => setRfcForm({ ...rfcForm, change_type: e.target.value })}><option value="standard">standard</option><option value="normal">normal</option><option value="emergency">emergency</option></select></div>
              <div className="field"><label>Risiko</label><select value={rfcForm.risk_level} onChange={(e) => setRfcForm({ ...rfcForm, risk_level: e.target.value })}><option value="low">low</option><option value="medium">medium</option><option value="high">high</option><option value="critical">critical</option></select></div>
            </div>
            <div className="field"><label>Rencana Implementasi</label><textarea rows={2} value={rfcForm.implementation_plan} onChange={(e) => setRfcForm({ ...rfcForm, implementation_plan: e.target.value })} /></div>
            <div className="field"><label>Rencana Rollback</label><textarea rows={2} value={rfcForm.rollback_plan} onChange={(e) => setRfcForm({ ...rfcForm, rollback_plan: e.target.value })} /></div>
            <div className="field">
              <label>CI Terdampak (Ctrl/Cmd untuk multi-pilih)</label>
              <select
                multiple
                size={4}
                value={rfcForm.ci_ids}
                onChange={(e) =>
                  setRfcForm({
                    ...rfcForm,
                    ci_ids: Array.from(e.target.selectedOptions).map((o) => o.value),
                  })
                }
              >
                {cis.map((c) => <option key={c.id} value={c.id}>{c.ci_code} — {c.name}</option>)}
              </select>
            </div>
            <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 8, marginTop: 14 }}>
              <button type="button" className="btn" onClick={() => setShowRfcModal(false)}>Batal</button>
              <button type="submit" className="btn btn-primary">Ajukan RFC</button>
            </div>
          </form>
        </div>
      )}

      {/* Modal Tambah User */}
      {showUserModal && (
        <div className="modal-backdrop">
          <form className="modal" onSubmit={handleCreateUser}>
            <h3>Tambah User Baru</h3>
            <div className="field"><label>Nama Lengkap*</label><input required value={userForm.full_name} onChange={(e) => setUserForm({ ...userForm, full_name: e.target.value })} /></div>
            <div className="field"><label>Email*</label><input type="email" required value={userForm.email} onChange={(e) => setUserForm({ ...userForm, email: e.target.value })} /></div>
            <div className="field"><label>Password*</label><input type="password" required value={userForm.password} onChange={(e) => setUserForm({ ...userForm, password: e.target.value })} /></div>
            <div className="form-grid">
              <div className="field"><label>Role</label><select value={userForm.role} onChange={(e) => setUserForm({ ...userForm, role: e.target.value })}><option value="admin">admin</option><option value="editor">editor</option><option value="viewer">viewer</option></select></div>
              <div className="field"><label>Departemen</label><input value={userForm.department} onChange={(e) => setUserForm({ ...userForm, department: e.target.value })} /></div>
            </div>
            <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 8, marginTop: 14 }}>
              <button type="button" className="btn" onClick={() => setShowUserModal(false)}>Batal</button>
              <button type="submit" className="btn btn-primary">Simpan</button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
}
