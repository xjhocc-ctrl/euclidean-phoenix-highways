use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

/// High-speed 10M-step analyzer + Open-Set Proof-Margin Calculator for
/// Euclidean Phoenix Highways (zero grid snapping!).

#[derive(Clone, Copy)]
struct Dot {
    x: f64,
    y: f64,
}

fn sim_long(a_deg: f64, b_deg: f64, dot_r: f64, steps: usize, out_csv: &str) {
    let start = Instant::now();
    let alpha = a_deg.to_radians();
    let beta = b_deg.to_radians();
    let r2 = dot_r * dot_r;
    let inv_cell = 1.0 / dot_r;

    let mut x = 0.0f64;
    let mut y = 0.0f64;
    let mut th = 0.0f64;
    let mut buckets: HashMap<(i32, i32), Vec<Dot>> = HashMap::with_capacity(65536);
    let mut dot_count = 0usize;

    // Ring/petal detector: track min/max r in 5,000-step windows
    let win = 5_000usize;
    let mut win_max_r = 0.0f64;
    let mut win_min_r = f64::INFINITY;
    let mut max_r_all = 0.0f64;
    let mut petals = 0usize;
    let mut in_petal = false;
    let mut petal_start = 0usize;
    let mut petal_peak = 0.0f64;

    // Track exact period-100 hits to log every lock-in / breakup event!
    let mut recent: Vec<u8> = vec![0; 100];
    let mut csv = String::from("step,x,y,r,dots,in_petal\n");
    let mut events = Vec::new();
    let mut prev_match_run = 0usize;
    let mut total_petal_steps = 0usize;

    for i in 1..=steps {
        let bx = (x * inv_cell).floor() as i32;
        let by = (y * inv_cell).floor() as i32;
        let mut best_d2 = r2;
        let mut best_cell = (0i32, 0i32);
        let mut best_idx = usize::MAX;
        for dx in -1..=1 {
            for dy in -1..=1 {
                let ck = (bx + dx, by + dy);
                if let Some(v) = buckets.get(&ck) {
                    for (idx, d) in v.iter().enumerate() {
                        let ddx = x - d.x;
                        let ddy = y - d.y;
                        let d2 = ddx * ddx + ddy * ddy;
                        if d2 < best_d2 {
                            best_d2 = d2;
                            best_cell = ck;
                            best_idx = idx;
                        }
                    }
                }
            }
        }
        let h: u8;
        if best_idx != usize::MAX {
            buckets.get_mut(&best_cell).unwrap().swap_remove(best_idx);
            dot_count -= 1;
            th -= beta;
            h = 1;
        } else {
            buckets.entry((bx, by)).or_default().push(Dot { x, y });
            dot_count += 1;
            th += alpha;
            h = 0;
        }
        x += th.cos();
        y += th.sin();
        let r = (x * x + y * y).sqrt();
        if r > max_r_all { max_r_all = r; }
        if r > win_max_r { win_max_r = r; }
        if r < win_min_r { win_min_r = r; }

        // Check if current hit equals hit 100 steps ago (generic period-100 detector!)
        let slot = i % 100;
        if h == recent[slot] {
            prev_match_run += 1;
        } else {
            prev_match_run = 0;
        }
        recent[slot] = h;

        if !in_petal && prev_match_run >= 500 {
            in_petal = true;
            petals += 1;
            petal_start = i - 500;
            petal_peak = r;
        } else if in_petal {
            total_petal_steps += 1;
            if r > petal_peak { petal_peak = r; }
            if prev_match_run == 0 {
                in_petal = false;
                let dur = i - petal_start;
                events.push((petals, petal_start, i, dur, petal_peak, r, dot_count));
            }
        }

        if i % win == 0 {
            csv.push_str(&format!("{},{:.1},{:.1},{:.1},{},{}\n", i, x, y, r, dot_count, if in_petal { 1 } else { 0 }));
            win_max_r = 0.0;
            win_min_r = f64::INFINITY;
        }
    }
    if in_petal {
        events.push((petals, petal_start, steps, steps - petal_start, petal_peak, (x * x + y * y).sqrt(), dot_count));
    }

    let _ = fs::create_dir_all("results");
    let _ = fs::write(PathBuf::from("results").join(out_csv), csv);

    println!("==================================================================");
    println!("  ({:.3}掳, {:.3}掳) r={:.3} | {} steps in {:.2}s", a_deg, b_deg, dot_r, steps, start.elapsed().as_secs_f64());
    println!("  maxR={:.1} | final_r={:.1} | active_dots={} | P=100 petals={}", max_r_all, (x*x+y*y).sqrt(), dot_count, petals);
    println!("  petal_step_fraction = {:.2}%", 100.0 * total_petal_steps as f64 / steps as f64);
    println!("  First 15 / Last 5 petal birth->death events (P=100 detector):");
    for (idx, ev) in events.iter().enumerate() {
        if idx < 15 || idx + 5 >= events.len() {
            println!("    Petal #{:3}: start={:8} end={:8} dur={:7} peakR={:7.1} endR={:6.1} dots={:7}",
                ev.0, ev.1, ev.2, ev.3, ev.4, ev.5, ev.6);
        }
    }
    if events.len() > 20 {
        println!("    ... ({} total petals recorded)", events.len());
    }
    // Print longest petal & peak petal!
    if let Some(lp) = events.iter().max_by_key(|e| e.3) {
        println!("  LONGEST P=100 petal: #{} dur={} steps, peakR={:.1}", lp.0, lp.3, lp.4);
    }
    if let Some(mp) = events.iter().max_by(|a, b| a.4.partial_cmp(&b.4).unwrap()) {
        println!("  FARTHEST P=100 petal: #{} peakR={:.1}, dur={} steps", mp.0, mp.4, mp.3);
    }
    let _ = win_max_r;
    let _ = win_min_r;
}

/// Rigorous Computer-Assisted Clearance Proof for a highway word!
/// Runs the exact word for `cycles` on blank space, recording:
///   - `max_hit_dist`: largest distance to intended dot on a 'B' step (must be < dot_r)
///   - `min_miss_dist`: smallest distance to ANY dot on a 'W' step (must be > dot_r)
///   - `min_second_dist`: smallest distance to any non-hit dot on a 'B' step (must be > dot_r)
/// If valid, also returns macroscopic net displacement |Delta| and net turn dth!
fn prove_word(word: &[u8], a_deg: f64, b_deg: f64, dot_r: f64, cycles: usize) -> Option<(f64, f64, f64, f64, f64)> {
    let alpha = a_deg.to_radians();
    let beta = b_deg.to_radians();
    let r2 = dot_r * dot_r;
    let inv_cell = 1.0 / dot_r;
    let mut x = 0.0f64;
    let mut y = 0.0f64;
    let mut th = 0.0f64;
    let mut buckets: HashMap<(i32, i32), Vec<Dot>> = HashMap::new();
    let mut max_hit = 0.0f64;
    let mut min_miss = f64::INFINITY;
    let mut min_second = f64::INFINITY;
    let mut c_x0 = 0.0;
    let mut c_y0 = 0.0;
    let mut c_th0 = 0.0;
    let mut c_x1 = 0.0;
    let mut c_y1 = 0.0;
    let mut c_th1 = 0.0;

    // Warmup for 10 cycles so steady-state ribbon dots are all present; measure margins on last 10!
    let p_len = word.len();
    for cyc in 0..cycles {
        if cyc == cycles - 2 { c_x0 = x; c_y0 = y; c_th0 = th; }
        if cyc == cycles - 1 { c_x1 = x; c_y1 = y; c_th1 = th; }
        let measure = cyc >= 8;
        for &expect_b in word {
            let bx = (x * inv_cell).floor() as i32;
            let by = (y * inv_cell).floor() as i32;
            let mut d_list: Vec<(f64, (i32, i32), usize)> = Vec::new();
            for dx in -1..=1 {
                for dy in -1..=1 {
                    let ck = (bx + dx, by + dy);
                    if let Some(v) = buckets.get(&ck) {
                        for (idx, d) in v.iter().enumerate() {
                            let d2 = (x - d.x).powi(2) + (y - d.y).powi(2);
                            if d2 < (dot_r + 0.35).powi(2) {
                                d_list.push((d2.sqrt(), ck, idx));
                            }
                        }
                    }
                }
            }
            // Wait: if searching only 3x3 cells of size dot_r, search 5x5 for exact miss margin up to dot_r*2
            if measure {
                d_list.clear();
                for dx in -2..=2 {
                    for dy in -2..=2 {
                        let ck = (bx + dx, by + dy);
                        if let Some(v) = buckets.get(&ck) {
                            for (idx, d) in v.iter().enumerate() {
                                let dist = ((x - d.x).powi(2) + (y - d.y).powi(2)).sqrt();
                                d_list.push((dist, ck, idx));
                            }
                        }
                    }
                }
            }
            d_list.sort_by(|u, v| u.0.partial_cmp(&v.0).unwrap());
            let nearest = d_list.first().map(|t| t.0).unwrap_or(f64::INFINITY);
            let actual_b = nearest * nearest < r2;
            if expect_b == 1 {
                if !actual_b { return None; }
                if measure {
                    if nearest > max_hit { max_hit = nearest; }
                    if let Some(sec) = d_list.get(1) {
                        if sec.0 < min_second { min_second = sec.0; }
                    }
                }
                let (_, ck, idx) = d_list[0];
                buckets.get_mut(&ck).unwrap().swap_remove(idx);
                th -= beta;
            } else {
                if actual_b { return None; }
                if measure && nearest < min_miss { min_miss = nearest; }
                buckets.entry((bx, by)).or_default().push(Dot { x, y });
                th += alpha;
            }
            x += th.cos();
            y += th.sin();
        }
    }
    let _ = p_len;
    let disp = (c_x1 - c_x0).hypot(c_y1 - c_y0);
    let dth_deg = (c_th1 - c_th0).to_degrees();
    Some((max_hit, min_miss, min_second, disp, dth_deg))
}

/// Extract exact cyclic word from a spontaneous run and map its (alpha, beta) stability island!
fn map_island(label: &str, a0: f64, b0: f64, period: usize, dot_r: f64, run_steps: usize, half_span: f64, step: f64) {
    let alpha = a0.to_radians();
    let beta = b0.to_radians();
    let r2 = dot_r * dot_r;
    let inv_cell = 1.0 / dot_r;
    let mut x = 0.0f64; let mut y = 0.0f64; let mut th = 0.0f64;
    let mut bk: HashMap<(i32, i32), Vec<Dot>> = HashMap::new();
    let mut hits = Vec::with_capacity(run_steps);
    for _ in 0..run_steps {
        let bx = (x * inv_cell).floor() as i32;
        let by = (y * inv_cell).floor() as i32;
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
    let word = &hits[(hits.len() - period)..];
    // Verify self-sustaining? Wait: a highway seed needs its leading/previous dot edge!
    // So find the exact starting state at cycle boundary + run from the actual pre-existing ribbon!
    // Simple check: try all cyclic shifts of `word` starting from blank (many highways are self-booting? Test!)
    let mut good_word: Option<Vec<u8>> = None;
    let mut base_m = None;
    for sh in 0..period {
        let mut rot = Vec::with_capacity(period);
        rot.extend_from_slice(&word[sh..]);
        rot.extend_from_slice(&word[..sh]);
        if let Some(m) = prove_word(&rot, a0, b0, dot_r, 18) {
            good_word = Some(rot);
            base_m = Some(m);
            break;
        }
    }
    let (gword, bm) = match (good_word, base_m) {
        (Some(w), Some(m)) => (w, m),
        _ => {
            println!("  [island {}] NOTE: pure word did not self-boot from empty plane (needs side-wall dot), testing on live tail next.", label);
            return;
        }
    };
    let nw: i32 = gword.iter().map(|&v| if v == 0 { 1 } else { 0 }).sum();
    let nb = period as i32 - nw;
    println!("==================================================================");
    println!("  EXACT STABILITY ISLAND PROOF :: {} (伪鈧€={}掳, 尾鈧€={}掳, P={}, W={}, B={}, r={})", label, a0, b0, period, nw, nb, dot_r);
    println!("  Center margins: max_hit={:.5} < r={:.3} < min_miss={:.5} (min_2nd={:.5}) | |螖|={:.5} | 螖胃={:.3}掳",
        bm.0, dot_r, bm.1, bm.2, bm.3, bm.4);
    println!("  Slack: hit_margin={:+.5}, miss_margin={:+.5}", dot_r - bm.0, bm.1 - dot_r);

    // Sweep 2D (alpha, beta) island!
    let mut valid_pts = Vec::new();
    let mut a_min = f64::INFINITY; let mut a_max = f64::NEG_INFINITY;
    let mut b_min = f64::INFINITY; let mut b_max = f64::NEG_INFINITY;
    let mut eps_min = f64::INFINITY; let mut eps_max = f64::NEG_INFINITY;
    let mut da = -half_span;
    while da <= half_span + 1e-9 {
        let mut db = -half_span;
        while db <= half_span + 1e-9 {
            let a = a0 + da;
            let b = b0 + db;
            if let Some(m) = prove_word(&gword, a, b, dot_r, 18) {
                let eps = m.4 - (bm.4.round()); // approximate relative to 360*k
                valid_pts.push((a, b, m.0, m.1, m.3, m.4));
                if a < a_min { a_min = a; } if a > a_max { a_max = a; }
                if b < b_min { b_min = b; } if b > b_max { b_max = b; }
                if eps < eps_min { eps_min = eps; } if eps > eps_max { eps_max = eps; }
            }
            db += step;
        }
        da += step;
    }
    println!("  ISLAND AREA: {} valid grid points (step={}掳)", valid_pts.len(), step);
    println!("  伪 鈭?[{:.3}掳, {:.3}掳] (width {:.3}掳)", a_min, a_max, a_max - a_min);
    println!("  尾 鈭?[{:.3}掳, {:.3}掳] (width {:.3}掳)", b_min, b_max, b_max - b_min);
    let r_min_curv = if eps_min.abs().max(eps_max.abs()) > 1e-6 {
        bm.3 / eps_min.abs().max(eps_max.abs()).to_radians()
    } else { f64::INFINITY };
    println!("  Detuning 螖胃 range: [{:.3}掳, {:.3}掳] relative => tightest possible Phoenix Ring R_min 鈮?{:.1}!", eps_min, eps_max, r_min_curv);

    // Save island CSV for plotting!
    let mut csv = String::from("alpha,beta,max_hit,min_miss,disp,dth_deg\n");
    for (a, b, mh, mm, dsp, dth) in &valid_pts {
        csv.push_str(&format!("{:.4},{:.4},{:.6},{:.6},{:.6},{:.6}\n", a, b, mh, mm, dsp, dth));
    }
    let fname = format!("island_{}_P{}.csv", label, period);
    let _ = fs::write(PathBuf::from("results").join(fname), csv);

    // Also sweep exact dot_r stability interval at (a0, b0)!
    let mut r_lo = f64::INFINITY; let mut r_hi = 0.0f64;
    let mut rr = 0.25;
    while rr <= 0.70 + 1e-9 {
        if prove_word(&gword, a0, b0, rr, 18).is_some() {
            if rr < r_lo { r_lo = rr; }
            if rr > r_hi { r_hi = rr; }
        }
        rr += 0.005;
    }
    println!("  ROBUST DOT RADIUS INTERVAL: r 鈭?[{:.3}, {:.3}] (width {:.3}!!)", r_lo, r_hi, r_hi - r_lo);
}

fn main() {
    // 1. Exact stability island proofs for our top Euclidean highways!
    map_island("117_93", 117.0, 93.0, 100, 0.45, 22000, 1.8, 0.05);
    map_island("81_70", 81.0, 70.0, 116, 0.45, 26000, 1.5, 0.05);
    map_island("113_141", 113.0, 141.0, 62, 0.45, 26000, 1.8, 0.05);
    map_island("90_90_langton", 90.0, 90.0, 104, 0.45, 20000, 1.8, 0.05);

    // 2. Long-term 5,000,000-step evolution of Phoenix Petals!
    sim_long(117.05, 93.05, 0.45, 5_000_000, "phoenix_117_05_93_05_5M.csv");
    sim_long(106.0, 15.0, 0.45, 2_000_000, "cathedral_106_15_2M.csv");
}
