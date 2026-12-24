import React, { useMemo, useRef, useState } from 'react';
import { Crosshair, Minus, Plus, RotateCcw } from 'lucide-react';
import type { CiRelationship, ConfigurationItem } from '../types';

type BlastMode = 'all' | 'downstream' | 'upstream';

interface DependencyGraphProps {
  cis: ConfigurationItem[];
  relationships: CiRelationship[];
  selectedCiId: string;
  onSelectCi: (ciId: string) => void;
}

interface NodePos {
  x: number;
  y: number;
  ci: ConfigurationItem;
}

const NODE_W = 128;
const NODE_H = 44;
const VIEW_W = 860;
const VIEW_H = 440;

const TYPE_ACCENT: Record<string, string> = {
  server: '#60a5fa',
  application: '#a78bfa',
  network: '#2dd4bf',
  database: '#f472b6',
  saas: '#38bdf8',
  endpoint: '#fbbf24',
};

export default function DependencyGraph({
  cis,
  relationships,
  selectedCiId,
  onSelectCi,
}: DependencyGraphProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const [zoom, setZoom] = useState(1);
  const [pan, setPan] = useState({ x: 0, y: 0 });
  const [isPanning, setIsPanning] = useState(false);
  const panStartRef = useRef({ x: 0, y: 0, panX: 0, panY: 0, moved: false });
  const [blastMode, setBlastMode] = useState<BlastMode>('all');
  const [hoveredCi, setHoveredCi] = useState<ConfigurationItem | null>(null);

  // Arrange nodes cleanly in a responsive ellipse around center
  const layout = useMemo(() => {
    const cx = VIEW_W / 2;
    const cy = VIEW_H / 2;
    const count = Math.max(cis.length, 1);
    const rx = Math.min(315, Math.max(200, count * 34));
    const ry = Math.min(155, Math.max(115, count * 18));

    const map = new Map<string, NodePos>();
    cis.forEach((ci, idx) => {
      const angle = (2 * Math.PI * idx) / count - Math.PI / 2;
      map.set(ci.id, {
        x: cx + rx * Math.cos(angle),
        y: cy + ry * Math.sin(angle),
        ci,
      });
    });
    return map;
  }, [cis]);

  // Compute BFS blast radius paths (nodes + exact edges + shortest depth)
  const blast = useMemo(() => {
    const downstreamNodes = new Map<string, number>();
    const upstreamNodes = new Map<string, number>();
    const downstreamEdges = new Set<string>();
    const upstreamEdges = new Set<string>();

    if (!selectedCiId) {
      return { downstreamNodes, upstreamNodes, downstreamEdges, upstreamEdges };
    }

    // Build adjacency lists
    const outgoing = new Map<string, CiRelationship[]>(); // source -> target (upstream dependency)
    const incoming = new Map<string, CiRelationship[]>(); // target -> source (downstream impact)
    relationships.forEach((r) => {
      const outList = outgoing.get(r.source_ci_id) ?? [];
      outList.push(r);
      outgoing.set(r.source_ci_id, outList);

      const inList = incoming.get(r.target_ci_id) ?? [];
      inList.push(r);
      incoming.set(r.target_ci_id, inList);
    });

    // BFS upstream (CIs that selected CI depends on)
    const uQueue: Array<{ id: string; depth: number }> = [{ id: selectedCiId, depth: 0 }];
    const uSeen = new Set<string>([selectedCiId]);
    while (uQueue.length > 0) {
      const cur = uQueue.shift()!;
      if (cur.depth >= 5) continue;
      for (const rel of outgoing.get(cur.id) ?? []) {
        upstreamEdges.add(rel.id);
        if (!uSeen.has(rel.target_ci_id)) {
          uSeen.add(rel.target_ci_id);
          upstreamNodes.set(rel.target_ci_id, cur.depth + 1);
          uQueue.push({ id: rel.target_ci_id, depth: cur.depth + 1 });
        }
      }
    }

    // BFS downstream (CIs affected if selected CI goes down)
    const dQueue: Array<{ id: string; depth: number }> = [{ id: selectedCiId, depth: 0 }];
    const dSeen = new Set<string>([selectedCiId]);
    while (dQueue.length > 0) {
      const cur = dQueue.shift()!;
      if (cur.depth >= 5) continue;
      for (const rel of incoming.get(cur.id) ?? []) {
        downstreamEdges.add(rel.id);
        if (!dSeen.has(rel.source_ci_id)) {
          dSeen.add(rel.source_ci_id);
          downstreamNodes.set(rel.source_ci_id, cur.depth + 1);
          dQueue.push({ id: rel.source_ci_id, depth: cur.depth + 1 });
        }
      }
    }

    return { downstreamNodes, upstreamNodes, downstreamEdges, upstreamEdges };
  }, [relationships, selectedCiId]);

  const activeDownstream = blastMode === 'all' || blastMode === 'downstream';
  const activeUpstream = blastMode === 'all' || blastMode === 'upstream';

  const getNodeRole = (ciId: string): 'selected' | 'downstream' | 'upstream' | 'both' | 'muted' | 'normal' => {
    if (!selectedCiId) return 'normal';
    if (ciId === selectedCiId) return 'selected';
    const isDown = activeDownstream && blast.downstreamNodes.has(ciId);
    const isUp = activeUpstream && blast.upstreamNodes.has(ciId);
    if (isDown && isUp) return 'both';
    if (isDown) return 'downstream';
    if (isUp) return 'upstream';
    return 'muted';
  };

  const getEdgeRole = (relId: string): 'downstream' | 'upstream' | 'both' | 'muted' | 'normal' => {
    if (!selectedCiId) return 'normal';
    const isDown = activeDownstream && blast.downstreamEdges.has(relId);
    const isUp = activeUpstream && blast.upstreamEdges.has(relId);
    if (isDown && isUp) return 'both';
    if (isDown) return 'downstream';
    if (isUp) return 'upstream';
    return 'muted';
  };

  const clampZoom = (z: number) => Math.min(3, Math.max(0.35, Number(z.toFixed(2))));

  const handleWheel = (e: React.WheelEvent<HTMLDivElement>) => {
    e.preventDefault();
    const factor = e.deltaY < 0 ? 1.12 : 0.89;
    setZoom((prev) => {
      const next = clampZoom(prev * factor);
      if (containerRef.current) {
        const rect = containerRef.current.getBoundingClientRect();
        const mx = e.clientX - rect.left - rect.width / 2;
        const my = e.clientY - rect.top - rect.height / 2;
        const ratio = next / prev;
        setPan((p) => ({
          x: mx - (mx - p.x) * ratio,
          y: my - (my - p.y) * ratio,
        }));
      }
      return next;
    });
  };

  const handlePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    setIsPanning(true);
    panStartRef.current = {
      x: e.clientX,
      y: e.clientY,
      panX: pan.x,
      panY: pan.y,
      moved: false,
    };
    e.currentTarget.setPointerCapture(e.pointerId);
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!isPanning) return;
    const dx = e.clientX - panStartRef.current.x;
    const dy = e.clientY - panStartRef.current.y;
    if (Math.abs(dx) > 4 || Math.abs(dy) > 4) {
      panStartRef.current.moved = true;
    }
    setPan({
      x: panStartRef.current.panX + dx,
      y: panStartRef.current.panY + dy,
    });
  };

  const handlePointerUp = (e: React.PointerEvent<HTMLDivElement>) => {
    if (isPanning) {
      setIsPanning(false);
      if (e.currentTarget.hasPointerCapture(e.pointerId)) {
        e.currentTarget.releasePointerCapture(e.pointerId);
      }
    }
  };

  const resetView = () => {
    setZoom(1);
    setPan({ x: 0, y: 0 });
  };

  const centerOnSelected = () => {
    const pos = layout.get(selectedCiId);
    if (!pos) return resetView();
    const dx = VIEW_W / 2 - pos.x;
    const dy = VIEW_H / 2 - pos.y;
    setZoom(1.25);
    setPan({ x: dx * 1.25, y: dy * 1.25 });
  };

  const edgeEndpoints = (s: NodePos, t: NodePos) => {
    const dx = t.x - s.x;
    const dy = t.y - s.y;
    const dist = Math.hypot(dx, dy) || 1;
    const ux = dx / dist;
    const uy = dy / dist;
    const padStart = Math.min(Math.abs(NODE_W / 2 / (ux || 0.001)), Math.abs(NODE_H / 2 / (uy || 0.001)));
    const padEnd = padStart + 6;
    return {
      x1: s.x + ux * Math.min(padStart, dist / 2),
      y1: s.y + uy * Math.min(padStart, dist / 2),
      x2: t.x - ux * Math.min(padEnd, dist / 2),
      y2: t.y - uy * Math.min(padEnd, dist / 2),
      mx: (s.x + t.x) / 2,
      my: (s.y + t.y) / 2,
    };
  };

  const selectedCi = cis.find((c) => c.id === selectedCiId) ?? null;

  return (
    <div className="card graph-card" style={{ marginBottom: 16 }}>
      <div className="graph-toolbar">
        <div className="graph-filter-group">
          <button
            type="button"
            className={`btn btn-sm ${blastMode === 'all' ? 'btn-primary' : ''}`}
            onClick={() => setBlastMode('all')}
          >
            Semua Jalur
          </button>
          <button
            type="button"
            className={`btn btn-sm ${blastMode === 'downstream' ? 'btn-blast-down' : ''}`}
            onClick={() => setBlastMode('downstream')}
          >
            Downstream ({blast.downstreamNodes.size})
          </button>
          <button
            type="button"
            className={`btn btn-sm ${blastMode === 'upstream' ? 'btn-blast-up' : ''}`}
            onClick={() => setBlastMode('upstream')}
          >
            Upstream ({blast.upstreamNodes.size})
          </button>
        </div>

        <div className="graph-zoom-group">
          <button type="button" className="btn btn-sm" title="Zoom Out" onClick={() => setZoom((z) => clampZoom(z - 0.2))}>
            <Minus size={13} />
          </button>
          <span className="graph-zoom-readout">{Math.round(zoom * 100)}%</span>
          <button type="button" className="btn btn-sm" title="Zoom In" onClick={() => setZoom((z) => clampZoom(z + 0.2))}>
            <Plus size={13} />
          </button>
          <button type="button" className="btn btn-sm" title="Fokus ke CI terpilih" onClick={centerOnSelected}>
            <Crosshair size={13} /> Fokus
          </button>
          <button type="button" className="btn btn-sm" title="Reset Zoom & Pan" onClick={resetView}>
            <RotateCcw size={13} /> Reset
          </button>
        </div>
      </div>

      <div
        ref={containerRef}
        className={`graph-viewport ${isPanning ? 'panning' : ''}`}
        onWheel={handleWheel}
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        onPointerCancel={handlePointerUp}
      >
        <svg viewBox={`0 0 ${VIEW_W} ${VIEW_H}`} className="graph-svg">
          <defs>
            <pattern id="graph-grid" width="28" height="28" patternUnits="userSpaceOnUse">
              <circle cx="1.5" cy="1.5" r="1" fill="#334155" opacity="0.5" />
            </pattern>
            <marker id="arrow-muted" markerWidth="8" markerHeight="8" refX="7" refY="3" orient="auto">
              <path d="M0,0 L0,6 L8,3 z" fill="#475569" />
            </marker>
            <marker id="arrow-down" markerWidth="8" markerHeight="8" refX="7" refY="3" orient="auto">
              <path d="M0,0 L0,6 L8,3 z" fill="#f87171" />
            </marker>
            <marker id="arrow-up" markerWidth="8" markerHeight="8" refX="7" refY="3" orient="auto">
              <path d="M0,0 L0,6 L8,3 z" fill="#38bdf8" />
            </marker>
            <marker id="arrow-both" markerWidth="8" markerHeight="8" refX="7" refY="3" orient="auto">
              <path d="M0,0 L0,6 L8,3 z" fill="#fbbf24" />
            </marker>
            <filter id="glow-down" x="-30%" y="-30%" width="160%" height="160%">
              <feDropShadow dx="0" dy="0" stdDeviation="3.5" floodColor="#ef4444" floodOpacity="0.65" />
            </filter>
            <filter id="glow-up" x="-30%" y="-30%" width="160%" height="160%">
              <feDropShadow dx="0" dy="0" stdDeviation="3.5" floodColor="#38bdf8" floodOpacity="0.65" />
            </filter>
            <filter id="glow-selected" x="-30%" y="-30%" width="160%" height="160%">
              <feDropShadow dx="0" dy="0" stdDeviation="5" floodColor="#60a5fa" floodOpacity="0.85" />
            </filter>
          </defs>

          <rect width={VIEW_W} height={VIEW_H} fill="url(#graph-grid)" />

          <g transform={`translate(${pan.x}, ${pan.y}) translate(${VIEW_W / 2}, ${VIEW_H / 2}) scale(${zoom}) translate(${-VIEW_W / 2}, ${-VIEW_H / 2})`}>
            {/* Edges */}
            {relationships.map((r) => {
              const s = layout.get(r.source_ci_id);
              const t = layout.get(r.target_ci_id);
              if (!s || !t) return null;
              const role = getEdgeRole(r.id);
              const pt = edgeEndpoints(s, t);
              const stroke =
                role === 'downstream'
                  ? '#f87171'
                  : role === 'upstream'
                  ? '#38bdf8'
                  : role === 'both'
                  ? '#fbbf24'
                  : '#475569';
              const marker =
                role === 'downstream'
                  ? 'url(#arrow-down)'
                  : role === 'upstream'
                  ? 'url(#arrow-up)'
                  : role === 'both'
                  ? 'url(#arrow-both)'
                  : 'url(#arrow-muted)';
              const highlighted = role === 'downstream' || role === 'upstream' || role === 'both';

              return (
                <g key={r.id} style={{ opacity: role === 'muted' ? 0.16 : 1, transition: 'opacity 0.2s ease' }}>
                  <line
                    x1={pt.x1}
                    y1={pt.y1}
                    x2={pt.x2}
                    y2={pt.y2}
                    stroke={stroke}
                    strokeWidth={highlighted ? 2.4 : 1.4}
                    className={highlighted ? 'edge-animated' : undefined}
                    markerEnd={marker}
                  />
                  {highlighted && (
                    <g transform={`translate(${pt.mx}, ${pt.my})`}>
                      <rect x={-38} y={-9} width={76} height={17} rx={4} fill="#0f172a" stroke={stroke} strokeWidth={0.8} opacity={0.94} />
                      <text textAnchor="middle" y={3} fill="#e2e8f0" fontSize="8.5" fontWeight="500">
                        {r.relationship_type}
                      </text>
                    </g>
                  )}
                </g>
              );
            })}

            {/* Nodes */}
            {Array.from(layout.values()).map(({ x, y, ci }) => {
              const role = getNodeRole(ci.id);
              const downDepth = blast.downstreamNodes.get(ci.id);
              const upDepth = blast.upstreamNodes.get(ci.id);
              const depth = role === 'downstream' ? downDepth : role === 'upstream' ? upDepth : role === 'both' ? Math.min(downDepth ?? 9, upDepth ?? 9) : undefined;

              const stroke =
                role === 'selected'
                  ? '#93c5fd'
                  : role === 'downstream'
                  ? '#f87171'
                  : role === 'upstream'
                  ? '#38bdf8'
                  : role === 'both'
                  ? '#fbbf24'
                  : TYPE_ACCENT[ci.ci_type] ?? '#475569';

              const fill =
                role === 'selected'
                  ? '#1e3a8a'
                  : role === 'downstream'
                  ? '#450a0a'
                  : role === 'upstream'
                  ? '#082f49'
                  : role === 'both'
                  ? '#422006'
                  : '#1e293b';

              const filter =
                role === 'selected'
                  ? 'url(#glow-selected)'
                  : role === 'downstream'
                  ? 'url(#glow-down)'
                  : role === 'upstream'
                  ? 'url(#glow-up)'
                  : undefined;

              return (
                <g
                  key={ci.id}
                  transform={`translate(${x}, ${y})`}
                  style={{
                    cursor: 'pointer',
                    opacity: role === 'muted' ? 0.22 : 1,
                    transition: 'opacity 0.2s ease',
                  }}
                  filter={filter}
                  onMouseEnter={() => setHoveredCi(ci)}
                  onMouseLeave={() => setHoveredCi((cur) => (cur?.id === ci.id ? null : cur))}
                  onClick={(e) => {
                    e.stopPropagation();
                    if (!panStartRef.current.moved) {
                      onSelectCi(ci.id);
                    }
                  }}
                >
                  <rect
                    x={-NODE_W / 2}
                    y={-NODE_H / 2}
                    width={NODE_W}
                    height={NODE_H}
                    rx={9}
                    fill={fill}
                    stroke={stroke}
                    strokeWidth={role === 'selected' ? 2.4 : role === 'muted' ? 1 : 1.8}
                  />
                  {/* Type indicator bar */}
                  <rect
                    x={-NODE_W / 2}
                    y={-NODE_H / 2}
                    width={4}
                    height={NODE_H}
                    rx={2}
                    fill={TYPE_ACCENT[ci.ci_type] ?? '#64748b'}
                  />
                  <text textAnchor="middle" y={-3} fill="#f8fafc" fontSize="11" fontWeight="700">
                    {ci.ci_code}
                  </text>
                  <text textAnchor="middle" y={12} fill="#cbd5e1" fontSize="9.2">
                    {ci.ci_type} · CIA {ci.criticality_score}/12
                  </text>

                  {/* Blast radius depth badge */}
                  {depth !== undefined && (
                    <g transform={`translate(${NODE_W / 2 - 4}, ${-NODE_H / 2 + 2})`}>
                      <rect
                        x={-16}
                        y={-9}
                        width={30}
                        height={16}
                        rx={8}
                        fill={role === 'downstream' ? '#ef4444' : role === 'upstream' ? '#0284c7' : '#d97706'}
                      />
                      <text textAnchor="middle" y={2.5} fill="#fff" fontSize="8.5" fontWeight="700">
                        H+{depth}
                      </text>
                    </g>
                  )}
                </g>
              );
            })}
          </g>
        </svg>

        {hoveredCi && (
          <div className="graph-tooltip">
            <strong>{hoveredCi.ci_code}</strong> — {hoveredCi.name}
            <div className="graph-tooltip-meta">
              <span>{hoveredCi.ci_type}</span>
              <span>{hoveredCi.status}</span>
              <span>Owner: {hoveredCi.owner_name}</span>
              <span>Skor CIA: {hoveredCi.criticality_score}/12</span>
            </div>
          </div>
        )}
      </div>

      <div className="graph-legend">
        <span><i className="dot" style={{ background: '#60a5fa' }} /> CI Terpilih{selectedCi ? `: ${selectedCi.ci_code}` : ''}</span>
        <span><i className="dot" style={{ background: '#f87171' }} /> Downstream (terdampak jika CI down)</span>
        <span><i className="dot" style={{ background: '#38bdf8' }} /> Upstream (dependensi CI)</span>
        <span><i className="dot" style={{ background: '#fbbf24' }} /> Siklus (keduanya)</span>
        <span className="graph-hint">Scroll untuk zoom · Drag area kosong untuk pan · Klik node untuk cek blast radius</span>
      </div>
    </div>
  );
}
