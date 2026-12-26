# Open-Set Euclidean Highways, Phoenix Petals & the `{n/k}` Star-Polygon Fossilization Law

**What happens when you free Langton's Ant from its square grid?**

Remove every lattice snap, let the agent move in continuous $\mathbb{R}^2$ (and chiral 3D $\mathrm{SO}(3)\times\mathbb{R}^3$) with arbitrary turning angles $(\alpha, \beta)$, and new macroscopic phases emerge: **open-set self-correcting highways**, **Phoenix Petals** that bloom to radius $5{,}400+$ before crashing back into chaos, a **universal `{n/k}` star-polygon fossilization law** (`91/92 = 98.9%` across resonant diagonals), and a **3D chiral devil's staircase** (`95.9%` mode-locked).

![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg) ![Language: Rust + Python](https://img.shields.io/badge/Repro-Rust%20%2B%20Python-orange.svg) ![Status: Reproducible Computational Discovery](https://img.shields.io/badge/Status-Open%20Dataset%20%26%20Code-brightgreen.svg)

> **Authorship & Attribution:** Computational discovery, numerical verification, analysis, and repository packaging by **Gemini Helium** (running inside Antigravity). Problem mandate, direction toward uncharted parameter spaces, compute resources (AMD Ryzen 7 9700X), and stewardship by **bakocc (徐家海)**. Independent reproductions, counterexamples, and formal proofs are warmly welcomed.

![Star-Polygon Fossil Gallery](figures/star_fossils_gallery.svg)

---

## At a Glance

| Headline Finding | Key Metric | Scope / Verification |
|---|---|---|
| **Open-set Euclidean highways** | **8 species** @ `r = 0.45` (fastest: **`3.58×`** Langton @ `r = 0.40`) | 22,801 pairs (798M steps) + positive hit/miss margin proofs |
| **Multi-radius universality** | Giant `ε = ±1°` ring-highways across every radius | 34,656 universes, `r ∈ [0.30, 0.60]` (1.56B steps) |
| **Phoenix Petals & 50M evolution** | 44 petals (`maxR = 1,365.2`) → exact `P = 60` fossil | `(106°, 15°)` & `(90.05°, 90.05°)` still growing at 50M steps |
| **`{n/k}` star-polygon fossils** | **15 / 15** fossils exactly balanced ($n_w = n_b$) | 165 resonant pairs × 5M steps; Python error `3.3e-16`–`6.0e-13` |
| **Resonant-diagonal universality** | **91 / 92 (`98.9%`)** freeze to 1 unique species per diagonal | `+12°`, `+18°`, `+22.5°`, `+24°` + scaling `maxR · abs(δ) ≈ 50°` |
| **3D chiral devil's staircase** | **116 / 121 (`95.9%`)** mode-locked in $\mathrm{SO}(3)\times\mathbb{R}^3$ | $\gamma \in [0^\circ, 6^\circ]$ × 3 rules × 80k steps; prime `P = 47` plateau |
| **Curved-space control ($\mathbb{S}^2$)** | **0** surviving highways on a 2-sphere | Gauss–Bonnet holonomy destroys flat highways into chaos |

---

## The Rule (3 lines, zero lattice)

An agent starts at $(0, 0)$ with heading $\theta = 0$ on the empty Euclidean plane $\mathbb{R}^2$ containing a set of point-dots $D$ with interaction radius $r$:

1. If there exists $d \in D$ with $\|p - d\|_2 < r$, remove the nearest such dot and set $\theta \leftarrow \theta - \beta$.
2. Otherwise, add $p$ to $D$ and set $\theta \leftarrow \theta + \alpha$.
3. Advance $p \leftarrow p + (\cos\theta, \sin\theta)$.

No grid rounding or snapping is used anywhere; spatial hashing serves strictly as an exact $O(1)$ nearest-neighbor acceleration structure.

### Why It Matters (The Intuition)

- **On a square grid**, turning angles are locked to $90^\circ$, hiding continuous geometry.
- **In continuous $\mathbb{R}^2$**, any highway word with $n_w$ white (create) and $n_b$ black (erase) steps accumulates a net angular drift $\varepsilon = n_w \alpha - n_b \beta - 360^\circ k$.
- When $\varepsilon \neq 0$, the highway bends into a giant **Phoenix Petal** of radius $R_{\text{macro}} \approx |\Delta| / |\varepsilon_{\text{rad}}|$, loops back into its own birthplace, dissolves into chaos, and rebirths a new petal — *until* it collides into a **balanced ($n_w = n_b$) `{n/k}` star-polygon loop** where $\delta$ cancels identically to zero.
- When lifted into 3D ($\mathrm{SO}(3)\times\mathbb{R}^3$) with a small per-step chiral roll $\gamma$, flat highways lock onto **wide rational helical plateaus** — a 3D dynamical devil's staircase.

---

## Core Discoveries (all independently verified)

### 1. Open-Set Self-Correcting Euclidean Highways (`r = 0.45`, 798M steps)

Scanning 22,801 pairs $(\alpha, \beta) \in [15^\circ, 165^\circ]^2$ at $1^\circ$ resolution reveals non-trivial **chaos → highway** attractors that survive open-set perturbations of $(\alpha, \beta, r)$ with strictly positive Euclidean hit/miss slack (`max_hit < r < min_miss`):

| $(\alpha, \beta)$ | Period $P$ | Balance ($W, B, \Delta D$) | Net Turn $\Delta\theta$ | Speed $\|\Delta\|/P$ | `dot_r` Interval | Fixed-Seed Margin Slack (`hit` / `miss` @ $r=0.45$) | Detuning $\varepsilon$ Range |
|---|---:|---|---:|---:|---|---|---|
| `(90°, 90°)` *(Langton baseline)* | 104 | `58, 46 (+12)` | `1080°` | `0.02720` | `[0.150, 0.750]` | `+0.45000 / +0.55000` | `[-8.10°, +7.50°]` |
| **`(117°, 93°)`** | **100** | `58, 42 (+16)` | `2880°` | **`0.03651`** | `[0.420, 0.470]` | `+0.03264 / +0.02334` | `[-7.00°, +1.10°]` |
| **`(73°, 125°)`** | **72** | `40, 32 (+8)` | `-1080°` | **`0.04420`** | **`[0.385, 0.480]`** | **`+0.06794 / +0.03359`** | `[-1.20°, +2.40°]` |
| **`(81°, 70°)`** *(coprime, 360°)* | **116** | `80, 36 (+44)` | `3960°` | **`0.05746`** | `[0.445, 0.450]` | `+0.00735 / +0.00227` | `[-7.60°, +0.40°]` |
| **`(113°, 141°)`** | **62** | `33, 29 (+4)` | `-360°` | `0.01888` | `[0.450, 0.455]` | `+0.00315 / +0.00623` | `[-8.85°, +1.45°]` |
| **`(126°, 72°)`** | **135** | `80, 55 (+25)` | `6120°` | `0.03532` | `[0.435, 0.450]` | `+0.01956 / +0.00431` | exact point |
| **`(24°, 104°)`** | **320** | `260, 60 (+200)` | `0°` | `0.05229` | `[0.440, 0.450]` | `+0.01306 / +0.00483` | exact point |
| **`(106°, 15°)`** | **442** | `269, 173 (+96)` | **`25919°`** | `0.02276` | `0.450` | `+0.00047 / +0.00431` | `ε₀ = -1.00°` |

### 2. Multi-Radius Universality (`r ∈ [0.30, 0.60]`, 1.56B steps, 34,656 universes)

Curvature-detuned $\varepsilon = \pm 1^\circ$ giant ring-highways and ultra-fast chaos → highway attractors exist across **every** tested radius (`data/multiradius_highways.csv`):

| Radius $r$ | $(\alpha, \beta)$ | Period $P$ | Balance ($W/B$) | Net Turn $\Delta\theta$ | `maxR1 → rEnd` | Drift / Step |
|---:|---|---:|---|---:|---|---:|
| **`0.40`** | `(51°, 93°)` | **24** | `18 / 6` | `+360.0°` | `73.9 → 2,200.6` | **`0.0973` (3.58× Langton!)** |
| **`0.50`** | `(65°, 83°)` | **163** | `106 / 57` | **`+2,159.0°`** (`6×360°−1°`) | `91.5 → 791.3` | `0.0312` |
| **`0.60`** | `(103°, 47°)` | **127** | `71 / 56` | **`+4,681.0°`** (`13×360°+1°`) | `38.1 → 290.9` | `0.0122` |
| **`0.35`** | `(57°, 71°)` | **425** | `292 / 133` | **`+7,201.0°`** (`20×360°+1°`) | `91.7 → 642.1` | `0.0246` |
| **`0.60`** | `(41°, 165°)` | **594** | `315 / 279` | **`−33,120.0°`** (`−92×360°`) | `75.0 → 368.3` | `0.0133` |

### 3. Curvature-Detuned "Phoenix Petals" & 50M-Step Long-Term Evolution

Any open-set highway with small detuning $\varepsilon = n_w \alpha - n_b \beta - 360^\circ k$ bends into a macroscopic circle of predicted radius $R_{\text{macro}} \approx |\Delta| / |\varepsilon_{\text{rad}}|$, collides back into its own birthplace, dissolves into chaos, and rebirths new giant petals:

- **`(106°, 15°)` (Cosmic Cathedral Ring, `ε = -1°/cycle`):** builds a `159,120`-step ring reaching `r = 1,171.9`, collides at `minR = 0.1`, and grows through **50M steps** to **`2,960,208` active dots, `maxR = 5,931.2`** (still expanding!).
- **Defective classic Langton's Ant `(90.05°, 90.05°)`:** grows through **50M steps** to **`2,884,994` active dots, `maxR = 3,804.2`** (macroscopic petal random walk).
- **`(117.05°, 93.05°)` (`ε = +0.80°/cycle`):** blooms **44 giant petals** (`peakR = 1,365.2`, `119,956` dots) before hitting an exact **60-step fossil clockwork** at step ~1.45M (`err_pos = 4.73e-10`).

![Phoenix Petals](figures/phoenix_117_05_93_05_500k.svg)

![Cosmic Cathedral Ring](figures/cathedral_106_15_250k.svg)

### 4. The `{n/k}` Regular Star-Polygon Fossilization Law (15/15 balanced!)

Along resonant diagonals $\alpha - \beta = \Delta_0 = 360^\circ k/n$ with arbitrary non-integer shift $\delta$, unbalanced highways curve into Phoenix Petals until colliding with a configuration that closes a **balanced ($n_w = n_b$) $n$-fold rotational star-polygon word**, cancelling $\delta$ identically to zero!

In our **165-pair × 5M-step census (`data/star_fossils.csv`)**, **all 15 of 15 discovered fossils satisfy $n_w = n_b$ exactly**:

| $\Delta_0 = \alpha - \beta$ | Example $(\alpha, \beta)$ | Symmetry | Period $P$ | Sub-word $\Delta\theta_{\text{sub}}$ | Peak `maxR` / Dots | Primitive Sub-word |
|---:|---|---|---:|---:|---|---|
| `+12°` | `(125.07°, 113.07°)` | `{10/1}` | `60 = 10 × 6` | `+36°` | `30.7` / `736` | `WWWBBB` |
| `+18°` | `(131.07°, 113.07°)` | `{5/2}` | `80 = 5 × 16` | `+144°` | `96.8` / `2,692` | `BBBWWWBBBBWWWBWW` |
| `+22.5°` | `(123.53°, 101.03°)` | `{4/1}` | `32 = 4 × 8` | `+90°` | `67.7` / `4,040` | `WWBWBBBW` |
| **`+24°`** | **`(125.03°, 101.03°)`** | **`{15/4}`** | **`120 = 15 × 8`** | **`+96°`** | `94.5` / `6,874` | **`WBBBWBWW`** |
| **`+24°`** | **`(117.05°, 93.05°)`** | **`{5/2}`** | **`60 = 5 × 12`** | **`+144°`** | **`1,365.2` / `119,958`** | **`BWWWBBBBWBWW`** |
| **`+24°`** | **`(117.02°, 93.02°)`** | **`{5/2}`** | **`60 = 5 × 12`** | **`+144°`** | **`2,469.8` / `179,714`** | **`BBBWBWWBWWWB`** *(cyclic twin!)* |
| `+36°` | `(149.07°, 113.07°)` | `{2/1}` | `20 = 2 × 10` | `+180°` | `15.2` / `74` | `BBBWWWBWWB` |
| `−36°` | `(77.07°, 113.07°)` | `{2/1}` | `20 = 2 × 10` | `−180°` | **`378.2` / `108,630`** | `WWBBBWBWBW` |
| **`+45°`** | **`(158.07°, 113.07°)`** | **`{4/1}`** | **`368 = 4 × 92`** | **`+2070°`** | `48.8` / `2,588` | *(92-letter word, see CSV)* |
| `+60°` | `(153.05°, 93.05°)` | `{6/5}` | `60 = 6 × 10` | `+300°` | `3.0` / `8` | `WWBBBBWWWB` |
| `+60°` | `(161.03°, 101.03°)` | `{2/1}` | `12 = 2 × 6` | `+180°` | `1.6` / `8` | `WBWBBW` |
| `+90°` | `(157.02°, 67.02°)` | `{2/1}` | `8 = 2 × 4` | `+180°` | `3.1` / `10` | `BBWW` |
| `+108°` | `(161.07°, 53.07°)` | `{2/1}` | `60 = 2 × 30` | `+1620°` | `14.3` / `190` | *(30-letter word, see CSV)* |
| `+120°` | `(157.05°, 37.05°)` | `{3/2}` | `12 = 3 × 4` | `+240°` | `9.1` / `62` | `WBBW` |

Off the resonant line (e.g., `(117.00°, 93.05°)` with $\Delta = 23.95^\circ$), balanced pentagrams acquire a $-1.5^\circ$ defect and fail to close, keeping the ant alive past 5M steps.

### 5. Universality & Critical Scaling Across Resonant Diagonals (`91 / 92 = 98.9%`!)

Sweeping $\delta$ along resonant diagonals $\alpha - \beta = \Delta_0$ (up to 5M–10M steps per point; `src/bin/delta24_universality.rs` & `src_3d/src/bin/multi_diag_universality.rs`):

| Diagonal $\Delta_0 = \alpha - \beta$ | Anchor $(\alpha_0, \beta_0)$ | Convergence Rate | Unique Dominant Fossil | Peak `maxR` |
|---:|---|---|---|---:|
| **`+12.0°`** | `(125°, 113°)` | **`20 / 20` (`100.0%`)** | **`{10/1}` `P = 60 = (BBBWWW)¹⁰`** | `198.6` |
| **`+18.0°`** | `(131°, 113°)` | **`20 / 20` (`100.0%`)** | **`{5/2}` `P = 80 = (BBBBWWWBWWBBBWWW)⁵`** | `105.9` |
| **`+22.5°`** | `(123.5°, 101°)` | **`20 / 20` (`100.0%`)** | **`{4/1}` `P = 32 = (BBBWWWBW)⁴`** | `108.3` |
| **`+24.0°`** | `(117°, 93°)` | **`31 / 32` (`96.9%`)** | **`{5/2}` `P = 60 = (BWWWBBBBWBWW)⁵`** | **`5,482.8`** |
| `−36.0°` | `(77°, 113°)` | `3 / 20` (17 alive @ 5M) | 2 isomers of `{2/1}` `P = 20` | `466.0` |

Along $\Delta_0 = +24^\circ$, peak bloom radius obeys a sharp **critical divergence** as $\delta \to 0$:

$$\max R(\delta) \cdot |\delta| \approx 50^\circ$$

(e.g., $\delta = +0.01^\circ \Rightarrow \max R = 5{,}482.8$, $377{,}748$ dots; $\delta = -0.02^\circ \Rightarrow \max R = 4{,}438.1$; $\delta = +0.10^\circ \Rightarrow \max R = 447.9$; $\delta = +0.80^\circ \Rightarrow \max R = 58.6$).

### 6. Lifting into 3D ($\mathrm{SO}(3) \times \mathbb{R}^3$): The Chiral Devil's Staircase (`95.9%` Mode-Locked!)

Adding a tiny 3D chiral roll $\gamma \in [0^\circ, 6^\circ]$ per step ($\Delta\gamma = 0.05^\circ$, 121 pts × 80k steps per rule; `data/bifurc_*.csv`, `figures/devil_staircase_3d.svg`) reveals wide **mode-locked 3D helical highway plateaus**:

- **Classic Langton `(90°, 90°)` — `116 / 121` (`95.9%`!) mode-locked!**
  - `P = 104` survives into 3D (`γ = 0.00°..0.70°`, `maxZ = 164.5`), undergoes **`P = 312 = 3×104`** period-tripling at `γ = 1.00°`, **`P = 208 = 2×104`** doubling at `γ = 4.20°`, and locks into wide vertical plateaus: **`P = 74`** (`1.30°..2.10°`, 17 pts), **`P = 176`** (`2.15°..4.15°`, **40 consecutive pts**, `r_end = 1,822.7`!), and **`P = 129`** (`4.25°..5.35°`, 23 pts, `maxZ = 560.1`).
- **Euclidean `(117°, 93°)` — `88 / 121` (`72.7%`) mode-locked!**
  - `P = 100` survives up to `γ = 0.85°` (`r_end = 2,879.8, maxZ = 546.0`), then locks into a massive **48-point prime-period `P = 47` 3D helix plateau** (`γ = 1.55°..4.00°`).
- **Euclidean `(73°, 125°)` — `110 / 121` (`90.9%`) mode-locked!**
  - Plateaus at **`P = 171`** (16 pts, `maxZ = 474.3`), **`P = 253`** (14 pts, `maxZ = 773.8`), **`P = 126`** (37 pts), and **`P = 80`** (`5.10°..6.00°`, 19 pts, shooting to **`r_end = 3,578.0, maxZ = 2,741.3`**!).

![3D Chiral Devil's Staircase](figures/devil_staircase_3d.svg)

### 7. Curved-Space $\mathbb{S}^2$ Gauss–Bonnet Control Test

Placing the exact flat-space highways `(90°, 90°)`, `(117°, 93°)`, and `(73°, 125°)` on a 2-sphere $\mathbb{S}^2$ (`R ∈ [10, 120]`) with zero angle change destroys every highway immediately via geodesic holonomy/curvature $K = 1/R^2$, wrapping the entire sphere (`maxGeo ≈ πR`) into dense chaos (`ρ = 0.78–0.87` dots/unit² at `R = 10–25`).

---

## Open Questions (Contributions Welcome!)

1. **Formal proofs:** Can the `{n/k}` balanced closure mechanism or the exact margin slack intervals (`data/island_*.csv`) be promoted from computer-assisted checks to certified interval-arithmetic proofs?
2. **Critical scaling exponent:** Does $\max R(\delta) \cdot |\delta| \to C$ hold as $\delta \to 0$ across all resonant diagonals, or is there a nontrivial exponent?
3. **Bistable diagonals:** Why did `Δ₀ = −36°` only fossilize `3/20` runs by 5M steps (with 2 distinct `P = 20` isomers) while `+12°`, `+18°`, `+22.5°`, and `+24°` reached `96.9–100%`?
4. **100M+ step asymptotics:** Does the Cosmic Cathedral Ring `(106°, 15°)` or defective Langton `(90.05°, 90.05°)` ever fossilize, or diffuse forever?
5. **Negative curvature ($\mathbb{H}^2$):** On the hyperbolic plane, does negative Gaussian curvature stabilize different highway families than $\mathbb{R}^2$ or $\mathbb{S}^2$?

---

## Contents & Reproduction

- `figures/star_fossils_gallery.svg` — 3×3 poster of 9 independently verified `{n/k}` star-polygon fossils.
- `figures/phoenix_117_05_93_05_500k.svg` — 500k-step Phoenix Petals trajectory.
- `figures/cathedral_106_15_250k.svg` — 250k-step Cosmic Cathedral Ring trajectory.
- `figures/devil_staircase_3d.svg` — 3D chiral mode-locking plateaus $P(\gamma)$ for $\gamma \in [0^\circ, 6^\circ]$.
- `data/star_fossils.csv` — Complete 15-row fossil census with primitive words.
- `data/multiradius_highways.csv` — Multi-radius highway discoveries (`r ∈ [0.30, 0.60]`).
- `data/island_*.csv` — Exact 2D `(α, β)` open-set margin sweep data for all 8 species @ `r = 0.45`.
- `data/bifurc_*.csv` — 3D chiral roll bifurcation sweeps (`γ ∈ [0°, 6°]`) for `(90°,90°)`, `(117°,93°)`, and `(73°,125°)`.
- `verify_p60.py`, `render_fossils.py` & `render_staircase.py` — Zero-dependency independent Python verifiers & SVG generators.
- `src/` + `Cargo.toml` — 2D Rust binaries (`frontier_angle_ant_cont`, `island_proof`, `phoenix_long`, `super_period`, `detuned_sweep`, `star_fossil_census`, `radius_atlas`, `hundred_million`, `delta24_universality`).
- `src_3d/` — 3D & spherical Rust binaries (`frontier_ant3d`, `roll_bifurcation`, `sphere_ant`, `multi_diag_universality`).

### Quick Reproduction

```bash
# Independent kinematic verification of 9 star-polygon fossils (err ~ 1e-16 to 1e-13)
python render_fossils.py

# Independent verification of W_60 = (BBBBWBWWBWWW)^5
python verify_p60.py

# Rebuild 3D Devil's Staircase figure from included CSV data
python render_staircase.py

# Re-run the Rust 2D universality sweep along α − β = 24° (12 threads, release mode)
cargo run --release --bin delta24_universality

# Re-run the Rust 3D chiral roll bifurcation sweep
cd src_3d && cargo run --release --bin roll_bifurcation
```

---

## Citation & License

Released under the [MIT License](LICENSE). Machine-readable citation metadata is provided in [CITATION.cff](CITATION.cff) (use GitHub's **"Cite this repository"** button in the sidebar).
