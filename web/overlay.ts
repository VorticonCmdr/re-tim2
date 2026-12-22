// HiDPI Playfield Overlay Canvas for Enhanced Mode:
// - 8px / 16px grid + smart alignment guides while dragging
// - Previous-run ghost trails (visible in Edit mode)
// - Trigger / zone inspector (air cones, anti-grav, heat/blast, laser paths, creature vision, power flow)
// - Colorblind laser & plug badges
// - Valid connector highlights & rubberband preview line
// - Locked vs. movable hover cues & invalid overlap selection highlight

export interface OverlayTrail {
  id: number;
  part_type: number;
  pts: [number, number][];
}

export interface OverlayPart {
  id: number;
  t: number;
  x: number;
  y: number;
  w: number;
  h: number;
  locked: boolean;
  dyn: boolean;
  f2: number;
  f3: number;
  st: number;
  fr: number;
  cx: number;
  cy: number;
  hx: number;
  hy: number;
  l1: number;
  l4: number;
  l5: number;
  beam: [number, number][];
}

export interface OverlayConnector {
  kind: "belt" | "rope" | "pulley" | "plug";
  x: number;
  y: number;
  in_range: boolean;
}

export interface OverlayData {
  origin_x: number;
  origin_y: number;
  field_w: number;
  field_h: number;
  running: boolean;
  drag_kind: string;
  selected_id: number | null;
  hovered_id: number | null;
  invalid_selected: boolean;
  trails: OverlayTrail[];
  parts: OverlayPart[];
  connectors: OverlayConnector[];
  conn_line: [number, number][];
}

export interface OverlayOptions {
  gridMode: "off" | "8" | "16";
  showTrails: boolean;
  showZones: boolean;
  colorblind: boolean;
  zoom: number;
  panX: number;
  panY: number;
  fbW: number;
  fbH: number;
}

export interface ScreenTransform {
  baseScale: number;
  scale: number;
  cx: number;
  cy: number;
  fbW: number;
  fbH: number;
  originX: number;
  originY: number;
}

export function computeTransform(
  viewW: number,
  viewH: number,
  fbW: number,
  fbH: number,
  zoom: number,
  panX: number,
  panY: number,
  originX = 0,
  originY = 0
): ScreenTransform {
  const baseScale = Math.max(0.1, Math.min(viewW / Math.max(1, fbW), viewH / Math.max(1, fbH)));
  const scale = baseScale * zoom;
  const cx = viewW * 0.5 - panX * scale;
  const cy = viewH * 0.5 - panY * scale;
  return { baseScale, scale, cx, cy, fbW, fbH, originX, originY };
}

export function worldToScreen(tf: ScreenTransform, wx: number, wy: number): [number, number] {
  return [
    tf.cx + (wx - tf.originX - tf.fbW * 0.5) * tf.scale,
    tf.cy + (wy - tf.originY - tf.fbH * 0.5) * tf.scale,
  ];
}

export function screenToWorld(tf: ScreenTransform, sx: number, sy: number): [number, number] {
  return [
    (sx - tf.cx) / tf.scale + tf.fbW * 0.5 + tf.originX,
    (sy - tf.cy) / tf.scale + tf.fbH * 0.5 + tf.originY,
  ];
}

const TRAIL_COLORS = [
  "#60a5fa",
  "#f472b6",
  "#34d399",
  "#fbbf24",
  "#a78bfa",
  "#fb7185",
  "#22d3ee",
  "#a3e635",
];

const LASER_INFO: Record<number, { color: string; code: string }> = {
  91: { color: "#ff4d5a", code: "R" },
  92: { color: "#4dff7c", code: "G" },
  93: { color: "#4da6ff", code: "B" },
  95: { color: "#facc15", code: "M" },
  96: { color: "#fb923c", code: "P" },
  148: { color: "#c084fc", code: "D" },
};

function drawBadge(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  text: string,
  bg: string,
  fg = "#111"
) {
  ctx.save();
  ctx.font = "bold 10px ui-monospace, SFMono-Regular, Menlo, monospace";
  const tw = ctx.measureText(text).width;
  const w = Math.max(16, tw + 8);
  const h = 15;
  ctx.fillStyle = bg;
  ctx.strokeStyle = "rgba(0,0,0,0.8)";
  ctx.lineWidth = 1.5;
  ctx.beginPath();
  ctx.roundRect(x - w / 2, y - h / 2, w, h, 4);
  ctx.fill();
  ctx.stroke();
  ctx.fillStyle = fg;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillText(text, x, y + 0.5);
  ctx.restore();
}

export class PlayfieldOverlay {
  private canvas: HTMLCanvasElement;
  private ctx: CanvasRenderingContext2D;
  private dpr = 1;
  private cssW = 0;
  private cssH = 0;

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    const ctx = canvas.getContext("2d");
    if (!ctx) throw new Error("Overlay 2D context unavailable");
    this.ctx = ctx;
    this.resize();
  }

  public resize(): void {
    const rect = this.canvas.getBoundingClientRect();
    const dpr = Math.max(1, Math.min(2, window.devicePixelRatio || 1));
    const w = Math.max(1, Math.round(rect.width));
    const h = Math.max(1, Math.round(rect.height));
    if (w !== this.cssW || h !== this.cssH || dpr !== this.dpr) {
      this.cssW = w;
      this.cssH = h;
      this.dpr = dpr;
      this.canvas.width = Math.round(w * dpr);
      this.canvas.height = Math.round(h * dpr);
    }
  }

  public clear(): void {
    this.ctx.setTransform(1, 0, 0, 1, 0, 0);
    this.ctx.clearRect(0, 0, this.canvas.width, this.canvas.height);
  }

  public render(data: OverlayData | null, opts: OverlayOptions, nowMs: number): void {
    this.resize();
    const ctx = this.ctx;
    ctx.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);
    ctx.clearRect(0, 0, this.cssW, this.cssH);
    if (!data) return;

    const tf = computeTransform(
      this.cssW,
      this.cssH,
      opts.fbW,
      opts.fbH,
      opts.zoom,
      opts.panX,
      opts.panY,
      data.origin_x,
      data.origin_y
    );

    const [fx0, fy0] = worldToScreen(tf, data.origin_x, data.origin_y);
    const [fx1, fy1] = worldToScreen(tf, data.origin_x + data.field_w, data.origin_y + data.field_h);

    ctx.save();
    ctx.beginPath();
    ctx.rect(fx0, fy0, fx1 - fx0, fy1 - fy0);
    ctx.clip();

    // 1. Optional 8px / 16px alignment grid.
    if (opts.gridMode !== "off" && !data.running) {
      const step = opts.gridMode === "8" ? 8 : 16;
      ctx.strokeStyle = opts.gridMode === "8" ? "rgba(255,255,255,0.08)" : "rgba(255,255,255,0.13)";
      ctx.lineWidth = 1;
      const startX = Math.floor(data.origin_x / step) * step;
      const startY = Math.floor(data.origin_y / step) * step;
      ctx.beginPath();
      for (let gx = startX; gx <= data.origin_x + data.field_w; gx += step) {
        const [sx] = worldToScreen(tf, gx, data.origin_y);
        const px = Math.round(sx) + 0.5;
        ctx.moveTo(px, fy0);
        ctx.lineTo(px, fy1);
      }
      for (let gy = startY; gy <= data.origin_y + data.field_h; gy += step) {
        const [, sy] = worldToScreen(tf, data.origin_x, gy);
        const py = Math.round(sy) + 0.5;
        ctx.moveTo(fx0, py);
        ctx.lineTo(fx1, py);
      }
      ctx.stroke();
    }

    // 2. Previous-run ghost trails (visible in Edit mode and softly during Run).
    if (opts.showTrails && data.trails.length > 0) {
      ctx.save();
      ctx.lineCap = "round";
      ctx.lineJoin = "round";
      for (let i = 0; i < data.trails.length; i++) {
        const t = data.trails[i];
        if (t.pts.length < 2) continue;
        const col = TRAIL_COLORS[i % TRAIL_COLORS.length];
        ctx.strokeStyle = col;
        ctx.globalAlpha = data.running ? 0.35 : 0.72;
        ctx.lineWidth = Math.max(1.5, 2.0);
        ctx.setLineDash([5, 5]);
        ctx.beginPath();
        const [s0x, s0y] = worldToScreen(tf, t.pts[0][0], t.pts[0][1]);
        ctx.moveTo(s0x, s0y);
        for (let j = 1; j < t.pts.length; j++) {
          const [sx, sy] = worldToScreen(tf, t.pts[j][0], t.pts[j][1]);
          ctx.lineTo(sx, sy);
        }
        ctx.stroke();
        ctx.setLineDash([]);

        // Start & end dots + occasional direction chevrons.
        ctx.globalAlpha = data.running ? 0.45 : 0.9;
        ctx.fillStyle = col;
        ctx.beginPath();
        ctx.arc(s0x, s0y, 3, 0, Math.PI * 2);
        ctx.fill();
        const last = t.pts[t.pts.length - 1];
        const [slx, sly] = worldToScreen(tf, last[0], last[1]);
        ctx.beginPath();
        ctx.arc(slx, sly, 4, 0, Math.PI * 2);
        ctx.fill();
        ctx.strokeStyle = "#000";
        ctx.lineWidth = 1;
        ctx.stroke();

        const step = Math.max(6, Math.floor(t.pts.length / 5));
        for (let j = step; j < t.pts.length; j += step) {
          const prev = t.pts[j - 1];
          const cur = t.pts[j];
          const dx = cur[0] - prev[0];
          const dy = cur[1] - prev[1];
          if (dx * dx + dy * dy < 4) continue;
          const ang = Math.atan2(dy, dx);
          const [ax, ay] = worldToScreen(tf, cur[0], cur[1]);
          ctx.beginPath();
          ctx.moveTo(ax, ay);
          ctx.lineTo(ax - Math.cos(ang - 0.5) * 6, ay - Math.sin(ang - 0.5) * 6);
          ctx.moveTo(ax, ay);
          ctx.lineTo(ax - Math.cos(ang + 0.5) * 6, ay - Math.sin(ang + 0.5) * 6);
          ctx.strokeStyle = col;
          ctx.lineWidth = 1.6;
          ctx.stroke();
        }
      }
      ctx.restore();
    }

    const partById = new Map<number, OverlayPart>();
    for (const p of data.parts) partById.set(p.id, p);

    // 3. Trigger / Zone Inspector overlay.
    if (opts.showZones) {
      this.renderZones(ctx, tf, data.parts, partById, nowMs);
    }

    // 4. Smart alignment guides while dragging a part (or placing paired RC Explosives).
    if (
      !data.running &&
      (data.drag_kind === "moving" || data.drag_kind === "place_paired") &&
      data.selected_id !== null
    ) {
      const sel = partById.get(data.selected_id);
      if (sel) {
        const sxs = [sel.x, sel.x + sel.w * 0.5, sel.x + sel.w];
        const sys = [sel.y, sel.y + sel.h * 0.5, sel.y + sel.h];
        ctx.save();
        ctx.strokeStyle = "#22d3ee";
        ctx.lineWidth = 1;
        ctx.setLineDash([4, 3]);
        const drawnX = new Set<number>();
        const drawnY = new Set<number>();
        for (const o of data.parts) {
          if (o.id === sel.id) continue;
          const oxs = [o.x, o.x + o.w * 0.5, o.x + o.w];
          const oys = [o.y, o.y + o.h * 0.5, o.y + o.h];
          for (const a of sxs) {
            for (const b of oxs) {
              if (Math.abs(a - b) <= 1.5 && !drawnX.has(Math.round(b))) {
                drawnX.add(Math.round(b));
                const [px] = worldToScreen(tf, b, 0);
                ctx.beginPath();
                ctx.moveTo(Math.round(px) + 0.5, fy0);
                ctx.lineTo(Math.round(px) + 0.5, fy1);
                ctx.stroke();
              }
            }
          }
          for (const a of sys) {
            for (const b of oys) {
              if (Math.abs(a - b) <= 1.5 && !drawnY.has(Math.round(b))) {
                drawnY.add(Math.round(b));
                const [, py] = worldToScreen(tf, 0, b);
                ctx.beginPath();
                ctx.moveTo(fx0, Math.round(py) + 0.5);
                ctx.lineTo(fx1, Math.round(py) + 0.5);
                ctx.stroke();
              }
            }
          }
        }
        ctx.restore();
      }
    }

    // 5. Locked vs. Movable hover cues & selected overlap border.
    if (!data.running) {
      if (data.hovered_id !== null && data.hovered_id !== data.selected_id) {
        const hp = partById.get(data.hovered_id);
        if (hp) {
          const [x0, y0] = worldToScreen(tf, hp.x, hp.y);
          const [x1, y1] = worldToScreen(tf, hp.x + hp.w, hp.y + hp.h);
          ctx.save();
          if (hp.locked) {
            ctx.strokeStyle = "rgba(180, 190, 210, 0.72)";
            ctx.setLineDash([4, 3]);
            ctx.lineWidth = 1.5;
            ctx.strokeRect(x0 - 1, y0 - 1, x1 - x0 + 2, y1 - y0 + 2);
            drawBadge(ctx, x1 - 8, y0 - 9, "LOCK", "rgba(30,36,48,0.9)", "#cbd5e1");
          } else {
            ctx.strokeStyle = "rgba(245, 185, 66, 0.9)";
            ctx.lineWidth = 2;
            ctx.strokeRect(x0 - 2, y0 - 2, x1 - x0 + 4, y1 - y0 + 4);
          }
          ctx.restore();
        }
      }
      if (data.selected_id !== null) {
        const sp = partById.get(data.selected_id);
        if (sp) {
          const [x0, y0] = worldToScreen(tf, sp.x, sp.y);
          const [x1, y1] = worldToScreen(tf, sp.x + sp.w, sp.y + sp.h);
          const pulse = 0.65 + 0.35 * Math.sin(nowMs * 0.008);
          ctx.save();
          ctx.strokeStyle = data.invalid_selected
            ? `rgba(239, 68, 68, ${pulse})`
            : `rgba(56, 189, 248, ${pulse})`;
          ctx.lineWidth = data.invalid_selected ? 3 : 2;
          ctx.setLineDash([6, 4]);
          ctx.strokeRect(x0 - 3, y0 - 3, x1 - x0 + 6, y1 - y0 + 6);
          ctx.restore();
        }
      }

      // Paired Remote Control (22) <-> RC Explosives (55) wireless RF link highlight.
      const focusId =
        data.drag_kind === "place_paired" && data.selected_id !== null
          ? data.selected_id
          : data.selected_id ?? data.hovered_id;
      if (focusId !== null) {
        const fp = partById.get(focusId);
        if (fp && (fp.t === 22 || fp.t === 55) && fp.l1 >= 0) {
          const partner = partById.get(fp.l1);
          if (partner) {
            const [ax, ay] = worldToScreen(tf, fp.x + fp.w * 0.5, fp.y + fp.h * 0.5);
            const [bx, by] = worldToScreen(
              tf,
              partner.x + partner.w * 0.5,
              partner.y + partner.h * 0.5
            );
            const [px0, py0] = worldToScreen(tf, partner.x, partner.y);
            const [px1, py1] = worldToScreen(tf, partner.x + partner.w, partner.y + partner.h);
            ctx.save();
            ctx.strokeStyle = "rgba(251, 146, 60, 0.9)";
            ctx.lineWidth = 2;
            ctx.setLineDash([5, 4]);
            ctx.strokeRect(px0 - 2, py0 - 2, px1 - px0 + 4, py1 - py0 + 4);
            ctx.lineDashOffset = -(nowMs * 0.035) % 9;
            ctx.beginPath();
            ctx.moveTo(ax, ay);
            ctx.lineTo(bx, by);
            ctx.stroke();
            ctx.setLineDash([]);
            ctx.lineDashOffset = 0;
            drawBadge(ctx, (ax + bx) * 0.5, (ay + by) * 0.5, "RF", "rgba(234,88,12,0.95)", "#fff");
            ctx.restore();
          }
        }
      }
    }

    // 6. Valid connector highlights & rubberband line.
    if (data.connectors.length > 0 || data.conn_line.length >= 2) {
      const pulse = 1 + 0.16 * Math.sin(nowMs * 0.009);
      const isBelt = data.drag_kind === "connect_belt";
      ctx.save();
      if (isBelt && data.conn_line.length >= 2) {
        const [hx, hy] = worldToScreen(tf, data.conn_line[0][0], data.conn_line[0][1]);
        const dx = data.conn_line[1][0] - data.conn_line[0][0];
        const dy = data.conn_line[1][1] - data.conn_line[0][1];
        const inRange = dx * dx + dy * dy < 140 * 140;
        ctx.strokeStyle = inRange ? "rgba(56, 189, 248, 0.35)" : "rgba(245, 158, 11, 0.45)";
        ctx.lineWidth = 1.4;
        ctx.setLineDash([5, 5]);
        ctx.beginPath();
        ctx.arc(hx, hy, 140 * tf.scale, 0, Math.PI * 2);
        ctx.stroke();
        ctx.setLineDash([]);
      }
      for (const c of data.connectors) {
        const [sx, sy] = worldToScreen(tf, c.x, c.y);
        const col = c.in_range ? "#22c55e" : "#f59e0b";
        ctx.strokeStyle = col;
        ctx.fillStyle = c.in_range ? "rgba(34,197,94,0.22)" : "rgba(245,158,11,0.16)";
        ctx.lineWidth = 2;
        ctx.beginPath();
        ctx.arc(sx, sy, (c.kind === "pulley" ? 9 : 7) * pulse, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();
        if (c.kind === "belt" && !c.in_range) {
          drawBadge(ctx, sx, sy + 18, "Too far", "rgba(245,158,11,0.92)", "#111");
        }
      }
      if (data.conn_line.length >= 2) {
        let lineColor = "#facc15";
        if (isBelt) {
          const dx = data.conn_line[1][0] - data.conn_line[0][0];
          const dy = data.conn_line[1][1] - data.conn_line[0][1];
          lineColor = dx * dx + dy * dy < 140 * 140 ? "#38bdf8" : "#f59e0b";
        }
        ctx.strokeStyle = lineColor;
        ctx.lineWidth = 2.2;
        ctx.setLineDash([6, 4]);
        ctx.beginPath();
        const [sx0, sy0] = worldToScreen(tf, data.conn_line[0][0], data.conn_line[0][1]);
        ctx.moveTo(sx0, sy0);
        for (let i = 1; i < data.conn_line.length; i++) {
          const [sx, sy] = worldToScreen(tf, data.conn_line[i][0], data.conn_line[i][1]);
          ctx.lineTo(sx, sy);
        }
        ctx.stroke();
      }
      ctx.restore();
    }

    // 7. Colorblind laser & electric plug/outlet badges.
    if (opts.colorblind) {
      let outletIdx = 1;
      const plugPair = new Map<number, string>();
      for (const p of data.parts) {
        if ((p.f3 & 2) !== 0) {
          const lbl = `E${outletIdx++}`;
          if (p.l4 >= 0) plugPair.set(p.l4, lbl);
          if (p.l5 >= 0) plugPair.set(p.l5, lbl);
          const [sx, sy] = worldToScreen(tf, p.x + p.w * 0.5, p.y - 6);
          drawBadge(ctx, sx, sy, lbl, "#facc15", "#111");
        }
      }
      for (const p of data.parts) {
        const li = LASER_INFO[p.t];
        if (li) {
          const [sx, sy] = worldToScreen(tf, p.x + p.w * 0.5, p.y - 6);
          drawBadge(ctx, sx, sy, li.code, li.color, "#0b0b0b");
        } else if ((p.f3 & 1) !== 0) {
          const lbl = plugPair.get(p.id) ?? "E?";
          const [sx, sy] = worldToScreen(tf, p.x + p.w * 0.5, p.y - 6);
          drawBadge(ctx, sx, sy, lbl, plugPair.has(p.id) ? "#fde047" : "#94a3b8", "#111");
        }
      }
    }

    ctx.restore();
  }

  private renderZones(
    ctx: CanvasRenderingContext2D,
    tf: ScreenTransform,
    parts: OverlayPart[],
    partById: Map<number, OverlayPart>,
    nowMs: number
  ): void {
    ctx.save();
    for (const p of parts) {
      const cx = p.x + p.w * 0.5;
      const cy = p.y + p.h * 0.5;
      const flipH = (p.f2 & 0x10) !== 0;

      // Air cones: Electric Fan (24), Bike Pump (16), Vacuum (51), Coffee Pot (62 steam).
      if (p.t === 24) {
        const dir = flipH ? -1 : 1;
        const [x0, y0] = worldToScreen(tf, cx + dir * (p.w * 0.35), p.y);
        const [x1, y1] = worldToScreen(tf, cx + dir * 150, p.y - 22);
        const [x2, y2] = worldToScreen(tf, cx + dir * 150, p.y + p.h + 22);
        const [x3, y3] = worldToScreen(tf, cx + dir * (p.w * 0.35), p.y + p.h);
        ctx.fillStyle = "rgba(56, 189, 248, 0.16)";
        ctx.strokeStyle = "rgba(56, 189, 248, 0.55)";
        ctx.lineWidth = 1.2;
        ctx.beginPath();
        ctx.moveTo(x0, y0);
        ctx.lineTo(x1, y1);
        ctx.lineTo(x2, y2);
        ctx.lineTo(x3, y3);
        ctx.closePath();
        ctx.fill();
        ctx.stroke();
      } else if (p.t === 51) {
        // Vacuum sucks upward from below its nozzle.
        const [x0, y0] = worldToScreen(tf, p.x, p.y + p.h);
        const [x1, y1] = worldToScreen(tf, p.x - 16, p.y + p.h + 110);
        const [x2, y2] = worldToScreen(tf, p.x + p.w + 16, p.y + p.h + 110);
        const [x3, y3] = worldToScreen(tf, p.x + p.w, p.y + p.h);
        ctx.fillStyle = "rgba(45, 212, 191, 0.14)";
        ctx.strokeStyle = "rgba(45, 212, 191, 0.5)";
        ctx.lineWidth = 1.2;
        ctx.beginPath();
        ctx.moveTo(x0, y0);
        ctx.lineTo(x1, y1);
        ctx.lineTo(x2, y2);
        ctx.lineTo(x3, y3);
        ctx.closePath();
        ctx.fill();
        ctx.stroke();
      } else if (p.t === 62) {
        // Coffee pot rising steam column.
        const [sx, sy0] = worldToScreen(tf, cx - 14, p.y - 90);
        const [sx1, sy1] = worldToScreen(tf, cx + 14, p.y);
        ctx.fillStyle = "rgba(226, 232, 240, 0.15)";
        ctx.strokeStyle = "rgba(226, 232, 240, 0.45)";
        ctx.fillRect(sx, sy0, sx1 - sx, sy1 - sy0);
        ctx.strokeRect(sx, sy0, sx1 - sx, sy1 - sy0);
      } else if (p.t === 69) {
        // Anti-Gravity Pad upward column.
        const [sx, sy0] = worldToScreen(tf, p.x - 6, p.y - 160);
        const [sx1, sy1] = worldToScreen(tf, p.x + p.w + 6, p.y + 4);
        ctx.fillStyle = "rgba(167, 139, 250, 0.18)";
        ctx.strokeStyle = "rgba(167, 139, 250, 0.65)";
        ctx.setLineDash([4, 4]);
        ctx.fillRect(sx, sy0, sx1 - sx, sy1 - sy0);
        ctx.strokeRect(sx, sy0, sx1 - sx, sy1 - sy0);
        ctx.setLineDash([]);
      } else if (p.t === 138 || p.t === 45 || p.t === 75 || p.t === 78) {
        // Heat / flame ignition zone.
        const [sx, sy] = worldToScreen(tf, cx, p.y + 6);
        const r = 24 * tf.scale;
        ctx.fillStyle = "rgba(251, 146, 60, 0.16)";
        ctx.strokeStyle = "rgba(251, 146, 60, 0.6)";
        ctx.beginPath();
        ctx.arc(sx, sy, r, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();
      } else if (p.t === 19 || p.t === 55 || p.t === 74) {
        // Explosive blast radius preview.
        const [sx, sy] = worldToScreen(tf, cx, cy);
        const r = (p.t === 74 ? 54 : 64) * tf.scale;
        ctx.fillStyle = "rgba(239, 68, 68, 0.11)";
        ctx.strokeStyle = "rgba(239, 68, 68, 0.52)";
        ctx.setLineDash([4, 4]);
        ctx.beginPath();
        ctx.arc(sx, sy, r, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();
        ctx.setLineDash([]);
      } else if (p.t === 12) {
        // Curie Cat 400px ground vision line!
        const dir = flipH ? -1 : 1;
        const [x0, y0] = worldToScreen(tf, cx, cy);
        const [x1, y1] = worldToScreen(tf, cx + dir * 400, cy - 28);
        const [x2, y2] = worldToScreen(tf, cx + dir * 400, cy + 28);
        ctx.fillStyle = "rgba(74, 222, 128, 0.12)";
        ctx.strokeStyle = "rgba(74, 222, 128, 0.5)";
        ctx.beginPath();
        ctx.moveTo(x0, y0);
        ctx.lineTo(x1, y1);
        ctx.lineTo(x2, y2);
        ctx.closePath();
        ctx.fill();
        ctx.stroke();
      } else if (p.t === 38) {
        // Solar Panel ±26px light detection box.
        const [sx0, sy0] = worldToScreen(tf, cx - 26, cy - 26);
        const [sx1, sy1] = worldToScreen(tf, cx + 26, cy + 26);
        ctx.fillStyle = "rgba(250, 204, 21, 0.12)";
        ctx.strokeStyle = "rgba(250, 204, 21, 0.55)";
        ctx.strokeRect(sx0, sy0, sx1 - sx0, sy1 - sy0);
        ctx.fillRect(sx0, sy0, sx1 - sx0, sy1 - sy0);
      } else if (p.t === 91 || p.t === 92 || p.t === 93 || p.t === 95) {
        // Laser beams (live traced path if available, otherwise subtle orientation hint).
        const col = LASER_INFO[p.t]?.color ?? "#fff";
        if (p.beam && p.beam.length >= 2) {
          ctx.strokeStyle = col;
          ctx.lineWidth = 2;
          ctx.setLineDash([6, 4]);
          ctx.beginPath();
          const [sx0, sy0] = worldToScreen(tf, p.beam[0][0], p.beam[0][1]);
          ctx.moveTo(sx0, sy0);
          for (let i = 1; i < p.beam.length; i++) {
            const [sx, sy] = worldToScreen(tf, p.beam[i][0], p.beam[i][1]);
            ctx.lineTo(sx, sy);
          }
          ctx.stroke();
          ctx.setLineDash([]);
        } else {
          const [sx0, sy0] = worldToScreen(tf, cx, cy);
          const dirX = flipH ? -1 : 1;
          const [sx1, sy1] = worldToScreen(tf, cx + dirX * 90, cy);
          ctx.strokeStyle = col;
          ctx.globalAlpha = 0.55;
          ctx.lineWidth = 1.5;
          ctx.setLineDash([4, 4]);
          ctx.beginPath();
          ctx.moveTo(sx0, sy0);
          ctx.lineTo(sx1, sy1);
          ctx.stroke();
          ctx.setLineDash([]);
          ctx.globalAlpha = 1;
        }
      }

      // Power flow links from outlets (`f3 & 2`) to plugged-in appliances (`l4`, `l5`).
      if ((p.f3 & 2) !== 0) {
        for (const tid of [p.l4, p.l5]) {
          if (tid < 0) continue;
          const target = partById.get(tid);
          if (!target) continue;
          const [ax, ay] = worldToScreen(tf, cx, cy);
          const [bx, by] = worldToScreen(tf, target.x + target.w * 0.5, target.y + target.h * 0.5);
          ctx.strokeStyle = "rgba(250, 204, 21, 0.85)";
          ctx.lineWidth = 2;
          ctx.setLineDash([6, 4]);
          ctx.lineDashOffset = -(nowMs * 0.03) % 10;
          ctx.beginPath();
          ctx.moveTo(ax, ay);
          ctx.lineTo(bx, by);
          ctx.stroke();
          ctx.setLineDash([]);
          ctx.lineDashOffset = 0;
        }
      }
      // Wireless RF link from Remote Control (22) to its paired RC Explosives (55).
      if (p.t === 22 && p.l1 >= 0) {
        const target = partById.get(p.l1);
        if (target) {
          const [ax, ay] = worldToScreen(tf, cx, cy);
          const [bx, by] = worldToScreen(tf, target.x + target.w * 0.5, target.y + target.h * 0.5);
          ctx.strokeStyle = "rgba(251, 146, 60, 0.88)";
          ctx.lineWidth = 2;
          ctx.setLineDash([5, 4]);
          ctx.lineDashOffset = -(nowMs * 0.035) % 9;
          ctx.beginPath();
          ctx.moveTo(ax, ay);
          ctx.lineTo(bx, by);
          ctx.stroke();
          ctx.setLineDash([]);
          ctx.lineDashOffset = 0;
          drawBadge(ctx, (ax + bx) * 0.5, (ay + by) * 0.5, "RF", "rgba(234,88,12,0.92)", "#fff");
        }
      }
    }
    ctx.restore();
  }
}
