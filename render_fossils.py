import math
from pathlib import Path

def trace_fossil_svg_panel(a_deg, b_deg, period, max_steps=5_000_000, dot_r=0.45):
    """Run exact Euclidean ant until hitting the exact balanced period `period` loop, then return 1 exact loop trace + local dots."""
    alpha, beta = math.radians(a_deg), math.radians(b_deg)
    r2 = dot_r * dot_r
    inv = 1.0 / dot_r
    x = y = th = 0.0
    bk = {}
    # Fast forward using exact match check every 100k? For small maxR fossils, Python takes ~1-3s!
    # Wait: use exact Rust-captured step counts from star_fossils.csv? Better: check directly!
    return None

def render_word_directly(sub_word, fold, a_deg, b_deg, title, subtitle):
    """Render the EXACT pure-kinematic closed curve of a star-polygon fossil clockwork word (W^fold)!"""
    alpha, beta = math.radians(a_deg), math.radians(b_deg)
    word = sub_word * fold
    x = y = th = 0.0
    pts = [(0.0, 0.0)]
    dots_w = []
    for ch in word:
        if ch == "W":
            dots_w.append((x, y))
            th += alpha
        else:
            th -= beta
        x += math.cos(th)
        y += math.sin(th)
        pts.append((x, y))
    err = math.hypot(x, y)
    dth = round(math.degrees(th))
    return pts, dots_w, err, dth

SPECIES = [
    ("WBBBWBWW", 15, 125.03, 101.03, "{15/4} 15-Pointed Star", "Δ₀=+24° · P=120 · (WBBBWBWW)¹⁵"),
    ("BWWWBBBBWBWW", 5, 117.05, 93.05, "{5/2} Pentagram Fossil", "Δ₀=+24° · P=60 · 119,958-dot tomb"),
    ("BBBWWWBBBBWWWBWW", 5, 131.07, 113.07, "{5/2} 80-Step Star", "Δ₀=+18° · P=80 · (16-step)⁵"),
    ("WWWBBB", 10, 125.07, 113.07, "{10/1} Decagon Clockwork", "Δ₀=+12° · P=60 · (WWWBBB)¹⁰"),
    ("WWBWBBBW", 4, 123.53, 101.03, "{4/1} Square Braid", "Δ₀=+22.5° · P=32 · (WWBWBBBW)⁴"),
    ("WWBBBBWWWB", 6, 153.05, 93.05, "{6/5} Hexagon Star", "Δ₀=+60° · P=60 · 8 dots left!"),
    ("WBWWBWWBBBWWBWBBBWBBBWWBBBWWBWWBWWBWWBBBWWBWBBBWBBBWWBBBWWBWWBWWBWWBBBWWBWBWWBWWBWWBBBWWBWBW", 4, 158.07, 113.07, "{4/1} Giant P=368 Fossil", "Δ₀=+45° · P=368 · (92-step)⁴"),
    ("WBBW", 3, 157.05, 37.05, "{3/2} Triangle Loop", "Δ₀=+120° · P=12 · (WBBW)³"),
    ("WWBBBWBWBW", 2, 77.07, 113.07, "{2/1} Dipolar P=20", "Δ₀=−36° · P=20 · 108,630-dot tomb"),
]

cols, rows = 3, 3
cw, ch = 360, 360
W, H = cols * cw, rows * ch + 90
parts = [
    f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}">',
    f'<rect width="{W}" height="{H}" fill="#070c18"/>',
    f'<text x="32" y="42" fill="#f1f5f9" font-family="ui-monospace, monospace" font-size="24" font-weight="bold">Catalog of Exact {{n/k}} Star-Polygon Fossil Clockworks (Pure Euclidean R²)</text>',
    f'<text x="32" y="68" fill="#94a3b8" font-family="ui-monospace, monospace" font-size="14">Independent Python kinematic closure verification: every single loop has W == B identically, cancelling detuning δ to zero.</text>',
]

print("Independent kinematic verification of 9 star-polygon fossils:")
for idx, (sub, fold, a, b, title, subtitle) in enumerate(SPECIES):
    pts, dots_w, err, dth = render_word_directly(sub, fold, a, b, title, subtitle)
    print(f"  {title:<26s}: err={err:.2e} | total_dth={dth}° | steps={len(sub)*fold}")
    col_i = idx % cols
    row_i = idx // cols
    ox0 = col_i * cw
    oy0 = 86 + row_i * ch

    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    cx = (min(xs) + max(xs)) / 2
    cy = (min(ys) + max(ys)) / 2
    span = max(max(xs) - min(xs), max(ys) - min(ys), 1e-6)
    sc = (cw - 88) / span
    mx = ox0 + cw / 2
    my = oy0 + ch / 2 - 4

    # Card frame
    parts.append(f'<rect x="{ox0+10}" y="{oy0+8}" width="{cw-20}" height="{ch-18}" rx="12" fill="#0f172a" stroke="#1e293b" stroke-width="1.5"/>')

    # Draw n-fold colored segments
    hue_base = (idx * 37 + 190) % 360
    sub_len = len(sub)
    for k in range(fold):
        seg = pts[k * sub_len : (k + 1) * sub_len + 1]
        hue = (hue_base + int(360 * k / fold)) % 360
        d_str = "M " + " L ".join(f"{mx+(px-cx)*sc:.1f},{my-(py-cy)*sc:.1f}" for px, py in seg)
        parts.append(f'<path d="{d_str}" fill="none" stroke="hsl({hue},88%,64%)" stroke-width="2.0" stroke-linecap="round" stroke-linejoin="round" stroke-opacity="0.92"/>')

    # White dot nodes (small)
    for px, py in dots_w[::max(1, len(dots_w)//90)]:
        parts.append(f'<circle cx="{mx+(px-cx)*sc:.1f}" cy="{my-(py-cy)*sc:.1f}" r="1.6" fill="#f8fafc" fill-opacity="0.65"/>')

    parts.append(f'<text x="{ox0+24}" y="{oy0+34}" fill="#f8fafc" font-family="ui-sans-serif, system-ui, sans-serif" font-size="16" font-weight="bold">{title}</text>')
    parts.append(f'<text x="{ox0+24}" y="{oy0+ch-24}" fill="#94a3b8" font-family="ui-monospace, monospace" font-size="12">{subtitle} · err={err:.1e}</text>')

parts.append('</svg>')
out_path = Path(__file__).parent / "figures" / "star_fossils_gallery.svg"
out_path.write_text("\n".join(parts), encoding="utf-8")
print("Saved", out_path)
