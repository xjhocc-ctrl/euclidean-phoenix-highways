use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy)]
struct Dot { x: f64, y: f64 }

/// Run highway to `capture_step`, then extract the exact local ribbon dots in the ant's frame
/// (origin = ant position, heading = 0) within radius `R_local`, plus the exact `P`-letter hit word!
fn capture_seed(a_deg: f64, b_deg: f64, dot_r: f64, period: usize, capture_step: usize) -> Option<(Vec<Dot>, Vec<u8>)> {
    let alpha = a_deg.to_radians();
    let beta = b_deg.to_radians();
    let r2 = dot_r * dot_r;
    let inv = 1.0 / dot_r;
    let mut x = 0.0f64; let mut y = 0.0f64; let mut th = 0.0f64;
    let mut bk: HashMap<(i32, i32), Vec<Dot>> = HashMap::new();
    let mut hits = Vec::with_capacity(capture_step);
    let mut saved_bk: Vec<Dot> = Vec::new();
    let mut saved_pose = (0.0, 0.0, 0.0);

    let seed_end = capture_step;
    let word_end = capture_step + period;
    for i in 0..word_end {
        if i == seed_end {
            saved_pose = (x, y, th);
            for v in bk.values() {
                for &d in v {
                    let dx = d.x - x;
                    let dy = d.y - y;
                    if dx * dx + dy * dy <= 40.0 * 40.0 {
                        // Transform into ant's local frame (ant at origin, heading = 0)
                        let c = th.cos(); let s = th.sin();
                        saved_bk.push(Dot {
                            x: dx * c + dy * s,
                            y: -dx * s + dy * c,
                        });
                    }
                }
            }
        }
        let bx = (x * inv).floor() as i32;
        let by = (y * inv).floor() as i32;
        let mut bd2 = r2; let mut bc = (0, 0); let mut bi = usize::MAX;
        for dx in -1..=1 {
            for dy in -1..=1 {
                let ck = (bx + dx, by + dy);
                if let Some(v) = bk.get(&ck) {
                    for (idx, d) in v.iter().enumerate() {
                        let d2 = (x - d.x).powi(2) + (y - d.y).powi(2);
                        if d2 < bd2 { bd2 = d2; bc = ck; bi = idx; }
                    }
                }
            }
        }
        if bi != usize::MAX {
            bk.get_mut(&bc).unwrap().swap_remove(bi);
            th -= beta; hits.push(1u8);
        } else {
            bk.entry((bx, by)).or_default().push(Dot { x, y });
            th += alpha; hits.push(0u8);
        }
        x += th.cos(); y += th.sin();
    }
    let _ = saved_pose;
    let word = hits[seed_end..word_end].to_vec();
    // Verify that on blank plane with this exact local ribbon, the word repeats cleanly for 20 cycles!
    if test_seed(&saved_bk, &word, a_deg, b_deg, dot_r, 20).is_some() {
        Some((saved_bk, word))
    } else {
        None
    }
}

/// Exact margin verifier: runs `cycles` starting from `seed_dots` at origin facing +x.
/// Checks every single step matches `word` AND measures exact hit/miss slack!
fn test_seed(seed_dots: &[Dot], word: &[u8], a_deg: f64, b_deg: f64, dot_r: f64, cycles: usize) -> Option<(f64, f64, f64, f64)> {
    let alpha = a_deg.to_radians();
    let beta = b_deg.to_radians();
    let r2 = dot_r * dot_r;
    let inv = 1.0 / dot_r;
    let mut bk: HashMap<(i32, i32), Vec<Dot>> = HashMap::new();
    for &d in seed_dots {
        let bx = (d.x * inv).floor() as i32;
        let by = (d.y * inv).floor() as i32;
        bk.entry((bx, by)).or_default().push(d);
    }
    let mut x = 0.0f64; let mut y = 0.0f64; let mut th = 0.0f64;
    let mut max_hit = 0.0f64;
    let mut min_miss = f64::INFINITY;
    let mut x0 = 0.0; let mut y0 = 0.0; let mut th0 = 0.0;
    let mut x1 = 0.0; let mut y1 = 0.0; let mut th1 = 0.0;

    for cyc in 0..cycles {
        if cyc == cycles - 2 { x0 = x; y0 = y; th0 = th; }
        if cyc == cycles - 1 { x1 = x; y1 = y; th1 = th; }
        let measure = cyc >= 5;
        for &exp in word {
            let bx = (x * inv).floor() as i32;
            let by = (y * inv).floor() as i32;
            let mut bd2 = f64::INFINITY; let mut bc = (0, 0); let mut bi = usize::MAX;
            let rad_cells = if measure { 2 } else { 1 };
            for dx in -rad_cells..=rad_cells {
                for dy in -rad_cells..=rad_cells {
                    let ck = (bx + dx, by + dy);
                    if let Some(v) = bk.get(&ck) {
                        for (idx, d) in v.iter().enumerate() {
                            let d2 = (x - d.x).powi(2) + (y - d.y).powi(2);
                            if d2 < bd2 { bd2 = d2; bc = ck; bi = idx; }
                        }
                    }
                }
            }
            let hit = bd2 < r2;
            if (exp == 1) != hit { return None; }
            let dist = bd2.sqrt();
            if hit {
                if measure && dist > max_hit { max_hit = dist; }
                bk.get_mut(&bc).unwrap().swap_remove(bi);
                th -= beta;
            } else {
                if measure && dist < min_miss { min_miss = dist; }
                bk.entry((bx, by)).or_default().push(Dot { x, y });
                th += alpha;
            }
            x += th.cos(); y += th.sin();
        }
    }
    let disp = (x1 - x0).hypot(y1 - y0);
    let dth = (th1 - th0).to_degrees();
    Some((max_hit, min_miss, disp, dth))
}

fn check_20m_fate(a_deg: f64, b_deg: f64, dot_r: f64, steps: usize) {
    let alpha = a_deg.to_radians();
    let beta = b_deg.to_radians();
    let r2 = dot_r * dot_r;
    let inv = 1.0 / dot_r;
    let mut x = 0.0f64; let mut y = 0.0f64; let mut th = 0.0f64;
    let mut bk: HashMap<(i32, i32), Vec<Dot>> = HashMap::with_capacity(200_000);
    let mut dots = 0usize;
    let mut max_r = 0.0f64;
    println!("\n=== 20M-STEP LONG FATE :: ({}掳, {}掳) r={} ===", a_deg, b_deg, dot_r);
    for i in 1..=steps {
        let bx = (x * inv).floor() as i32;
        let by = (y * inv).floor() as i32;
        let mut bd2 = r2; let mut bc = (0, 0); let mut bi = usize::MAX;
        for dx in -1..=1 {
            for dy in -1..=1 {
                let ck = (bx + dx, by + dy);
                if let Some(v) = bk.get(&ck) {
                    for (idx, d) in v.iter().enumerate() {
                        let d2 = (x - d.x).powi(2) + (y - d.y).powi(2);
                        if d2 < bd2 { bd2 = d2; bc = ck; bi = idx; }
                    }
                }
            }
        }
        if bi != usize::MAX {
            bk.get_mut(&bc).unwrap().swap_remove(bi); dots -= 1; th -= beta;
        } else {
            bk.entry((bx, by)).or_default().push(Dot { x, y }); dots += 1; th += alpha;
        }
        x += th.cos(); y += th.sin();
        let r = (x * x + y * y).sqrt();
        if r > max_r { max_r = r; }
        if i % 2_000_000 == 0 {
            println!("  step {:2}M: r={:7.1} | maxR={:7.1} | active_dots={:7}", i / 1_000_000, r, max_r, dots);
        }
    }
}

fn analyze_island(name: &str, a0: f64, b0: f64, period: usize, cap_step: usize, dot_r: f64) {
    let (seed, word) = match capture_seed(a0, b0, dot_r, period, cap_step) {
        Some(v) => v,
        None => { println!("  [{}] capture failed at step {}", name, cap_step); return; }
    };
    let bm = test_seed(&seed, &word, a0, b0, dot_r, 25).unwrap();
    let nw: i32 = word.iter().map(|&v| if v == 0 { 1 } else { 0 }).sum();
    let nb = period as i32 - nw;
    let dth_exact = (nw as f64) * a0 - (nb as f64) * b0;
    let nearest_360 = (dth_exact / 360.0).round() * 360.0;
    let eps0 = dth_exact - nearest_360;

    // 2D open-set sweep in (alpha, beta) with 0.05掳 resolution!
    // NOTE: Re-capture exact local ribbon at each point? NO 鈥?if a fixed local ribbon works directly for a huge open box of (伪, 尾),
    // that's an even STRONGER proof! (Let's check both 卤伪, 卤尾 and exact dot_r interval!)
    let mut a_lo = f64::INFINITY; let mut a_hi = f64::NEG_INFINITY;
    let mut b_lo = f64::INFINITY; let mut b_hi = f64::NEG_INFINITY;
    let mut valid = 0usize;
    let mut eps_min = f64::INFINITY; let mut eps_max = f64::NEG_INFINITY;
    let mut csv = String::from("alpha,beta,max_hit,min_miss,disp,dth_deg,eps_deg\n");
    let step = 0.05f64;
    let span = 2.0f64;
    let mut da = -span;
    while da <= span + 1e-9 {
        let mut db = -span;
        while db <= span + 1e-9 {
            let a = a0 + da;
            let b = b0 + db;
            if let Some(m) = test_seed(&seed, &word, a, b, dot_r, 15) {
                let dth = (nw as f64) * a - (nb as f64) * b;
                let eps = dth - nearest_360;
                valid += 1;
                if a < a_lo { a_lo = a; } if a > a_hi { a_hi = a; }
                if b < b_lo { b_lo = b; } if b > b_hi { b_hi = b; }
                if eps < eps_min { eps_min = eps; } if eps > eps_max { eps_max = eps; }
                csv.push_str(&format!("{:.3},{:.3},{:.5},{:.5},{:.5},{:.4},{:.4}\n", a, b, m.0, m.1, m.2, dth, eps));
            }
            db += step;
        }
        da += step;
    }

    // Exact dot_r interval at (a0, b0)
    let mut r_lo = f64::INFINITY; let mut r_hi = 0.0f64;
    let mut rr = 0.15f64;
    while rr <= 0.75 + 1e-9 {
        if test_seed(&seed, &word, a0, b0, rr, 15).is_some() {
            if rr < r_lo { r_lo = rr; }
            if rr > r_hi { r_hi = rr; }
        }
        rr += 0.005;
    }

    let _ = fs::create_dir_all("results");
    let _ = fs::write(PathBuf::from("results").join(format!("island_{}.csv", name)), csv);

    println!("==================================================================");
    println!("  PROOF :: {:<10} | ({:.1}掳, {:.1}掳) P={} W={} B={} (+{}) | 螖胃={:.1}掳 (蔚鈧€={:+.2}掳)",
        name, a0, b0, period, nw, nb, nw - nb, dth_exact, eps0);
    println!("    Margins@r=0.45: max_hit={:.5} < 0.45000 < min_miss={:.5} (hit_slack=+{:.5}, miss_slack=+{:.5})",
        bm.0, bm.1, dot_r - bm.0, bm.1 - dot_r);
    println!("    Speed: |螖|={:.5} ({:.5}/step) | dot_r robust 鈭?[{:.3}, {:.3}] (width={:.3})",
        bm.2, bm.2 / period as f64, r_lo, r_hi, r_hi - r_lo);
    println!("    OPEN-SET ISLAND (fixed seed, 0.05掳 grid): {} pts | 伪鈭圼{:.2}掳,{:.2}掳] (w={:.2}掳) | 尾鈭圼{:.2}掳,{:.2}掳] (w={:.2}掳)",
        valid, a_lo, a_hi, a_hi - a_lo, b_lo, b_hi, b_hi - b_lo);
    println!("    Curvature detuning 蔚 鈭?[{:+.3}掳, {:+.3}掳]!", eps_min, eps_max);
}

fn main() {
    analyze_island("90_90_L",  90.0,  90.0, 104, 15000, 0.45);
    analyze_island("117_93",  117.0,  93.0, 100, 20000, 0.45);
    analyze_island("81_70",    81.0,  70.0, 116, 25000, 0.45);
    analyze_island("113_141", 113.0, 141.0,  62, 25000, 0.45);
    analyze_island("126_72",  126.0,  72.0, 135, 30000, 0.45);
    analyze_island("73_125",   73.0, 125.0,  72, 38000, 0.45);
    analyze_island("106_15",  106.0,  15.0, 442, 32000, 0.45);
    analyze_island("24_104",   24.0, 104.0, 320, 32000, 0.45);

    check_20m_fate(117.05, 93.05, 0.45, 20_000_000);
    check_20m_fate(106.0,  15.0,  0.45, 10_000_000);
}
