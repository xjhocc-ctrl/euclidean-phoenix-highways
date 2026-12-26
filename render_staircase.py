import csv
from pathlib import Path

def load_bif(path):
    rows = []
    with open(path, encoding="utf-8") as f:
        for r in csv.DictReader(f):
            rows.append((float(r["gamma"]), int(r["period"]), float(r["r_end"]), float(r["max_z"])))
    return rows

ROOT = Path(__file__).parent
panels = [
    ("Classic Langton (90°, 90°) — 116/121 (95.9%) Mode-Locked", ROOT / "data" / "bifurc_90_90.csv", "#38bdf8",
     [(2.15, 4.15, 176, "P=176 (40 pts)"), (4.25, 5.35, 129, "P=129 (23)"), (1.30, 2.10, 74, "P=74 (17)"), (0.0, 0.70, 104, "P=104")]),
    ("Euclidean (117°, 93°) — 88/121 (72.7%) Mode-Locked", ROOT / "data" / "bifurc_117_93.csv", "#f43f5e",
     [(1.55, 4.00, 47, "P=47 PRIME (48 pts)"), (0.0, 0.90, 100, "P=100 (16)")]),
    ("Euclidean (73°, 125°) — 110/121 (90.9%) Mode-Locked", ROOT / "data" / "bifurc_73_125.csv", "#a78bfa",
     [(3.25, 5.05, 126, "P=126 (37 pts)"), (5.10, 6.00, 80, "P=80 (19)"), (1.35, 2.10, 171, "P=171"), (2.55, 3.20, 253, "P=253")]),
]

W, H = 980, 740
parts = [
    f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}">',
    f'<rect width="{W}" height="{H}" fill="#070c18"/>',
    f'<text x="40" y="42" fill="#f1f5f9" font-family="ui-sans-serif, system-ui, sans-serif" font-size="22" font-weight="bold">3D Chiral Devil\'s Staircase: Period Plateaus P(γ) for γ ∈ [0°, 6°]</text>',
    f'<text x="40" y="66" fill="#94a3b8" font-family="ui-monospace, monospace" font-size="13">SO(3) × R³ grid-free ant (dot_r=0.45, 80,000 steps per point, Δγ=0.05°). Unlabeled gaps = unlocked/P&gt;700.</text>',
]

pw, ph = 880, 178
px0 = 64
for idx, (title, path, color, labels) in enumerate(panels):
    py0 = 96 + idx * 210
    rows = load_bif(path)
    parts.append(f'<rect x="{px0}" y="{py0}" width="{pw}" height="{ph}" rx="8" fill="#0f172a" stroke="#1e293b" stroke-width="1.5"/>')
    parts.append(f'<text x="{px0+12}" y="{py0+22}" fill="#e2e8f0" font-family="ui-sans-serif, system-ui, sans-serif" font-size="14" font-weight="bold">{title}</text>')

    # Y scale: P in [0, 620]
    y_min_plot = py0 + ph - 26
    y_max_plot = py0 + 36
    def gx(g): return px0 + 14 + (g / 6.0) * (pw - 28)
    def gy(p): return y_min_plot - (min(p, 620) / 620.0) * (y_min_plot - y_max_plot)

    # Grid lines
    for pval in (100, 200, 300, 400, 500):
        yy = gy(pval)
        parts.append(f'<line x1="{px0+14}" y1="{yy:.1f}" x2="{px0+pw-14}" y2="{yy:.1f}" stroke="#1e293b" stroke-width="1"/>')
        parts.append(f'<text x="{px0-6}" y="{yy+4:.1f}" text-anchor="end" fill="#64748b" font-family="ui-monospace, monospace" font-size="11">{pval}</text>')
    for gval in range(0, 7):
        xx = gx(gval)
        parts.append(f'<line x1="{xx:.1f}" y1="{y_max_plot:.1f}" x2="{xx:.1f}" y2="{y_min_plot:.1f}" stroke="#1e293b" stroke-width="0.7" stroke-dasharray="3,3"/>')
        if idx == 2:
            parts.append(f'<text x="{xx:.1f}" y="{py0+ph-8}" text-anchor="middle" fill="#94a3b8" font-family="ui-monospace, monospace" font-size="12">{gval}°</text>')

    # Plot dots for locked periods
    for g, p, re, mz in rows:
        if p == 0:
            parts.append(f'<rect x="{gx(g)-1.5:.1f}" y="{y_min_plot-2:.1f}" width="3" height="4" fill="#475569" opacity="0.5"/>')
        else:
            parts.append(f'<circle cx="{gx(g):.1f}" cy="{gy(p):.1f}" r="3.2" fill="{color}" opacity="0.95"/>')

    # Plateau annotations
    for g1, g2, pv, txt in labels:
        xm = gx((g1 + g2) / 2)
        ym = gy(pv) - 9
        if ym < py0 + 38: ym = gy(pv) + 16
        parts.append(f'<text x="{xm:.1f}" y="{ym:.1f}" text-anchor="middle" fill="#f8fafc" font-family="ui-monospace, monospace" font-size="11" font-weight="bold">{txt}</text>')

parts.append(f'<text x="{W/2}" y="{H-12}" text-anchor="middle" fill="#94a3b8" font-family="ui-sans-serif, system-ui, sans-serif" font-size="13">3D Chiral Roll Angle γ (degrees per step)</text>')
parts.append('</svg>')
out = ROOT / "figures" / "devil_staircase_3d.svg"
out.write_text("\n".join(parts), encoding="utf-8")
print("Saved", out)
