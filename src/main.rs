use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

/// TRUE EUCLIDEAN (GRID-FREE!) Continuous-Plane Angle Ant:
///   No round() lattice snapping anywhere!
///   The ant walks on R^2 with step length 1.0 and heading theta.
///   Spatial bucket map is ONLY an acceleration structure for exact Euclidean distance < R.
///   Rule:
///     Check if exact point (x, y) lies within Euclidean distance R of any existing ink dot.
///     - If YES (inside dot): remove the nearest overlapping dot, turn RIGHT by beta.
///     - If NO  (clean paper): drop a new ink dot at exact (x, y), turn LEFT by alpha.
///     Step forward 1.0 along (cos(theta), sin(theta)).
///
/// This completely eliminates integer-lattice artifacts so any highway, crystal, or
/// late-emergence breakout is 100% genuine continuous Euclidean geometry!

#[derive(Clone, Copy)]
struct Dot {
    x: f64,
    y: f64,
}

#[derive(Clone, Copy)]
struct Res {
    alpha: f64,
    beta: f64,
    r_mid: f64,
    r_end: f64,
    max_r_first: f64,
    late_drift: f64,
    breakout: f64,
    dots: usize,
    hits: usize,
    kind: u8, // 0=crystal/trap, 1=cloud, 2=highway, 3=late_breakout
}

fn sim_euclidean(alpha_deg: f64, beta_deg: f64, dot_r: f64, steps: usize) -> Res {
    let alpha = alpha_deg.to_radians();
    let beta = beta_deg.to_radians();
    let r2 = dot_r * dot_r;
    let inv_cell = 1.0 / dot_r;

    let mut x = 0.0f64;
    let mut y = 0.0f64;
    let mut th = 0.0f64;
    let mut buckets: HashMap<(i32, i32), Vec<Dot>> = HashMap::with_capacity(2048);
    let mut dot_count = 0usize;
    let mut hits = 0usize;

    let half = steps / 2;
    let mut r_mid = 0.0;
    let mut max_r_first = 0.0;
    let mut cur_max_r = 0.0f64;

    for i in 0..steps {
        let bx = (x * inv_cell).floor() as i32;
        let by = (y * inv_cell).floor() as i32;

        // Exact nearest dot within distance < dot_r (search 3x3 neighbor buckets)
        let mut best_d2 = r2;
        let mut best_cell = (0i32, 0i32);
        let mut best_idx = usize::MAX;
        for dx in -1..=1 {
            for dy in -1..=1 {
                let ck = (bx + dx, by + dy);
                if let Some(vec) = buckets.get(&ck) {
                    for (idx, d) in vec.iter().enumerate() {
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

        if best_idx != usize::MAX {
            // Hit existing Euclidean dot -> erase & turn RIGHT by beta
            let v = buckets.get_mut(&best_cell).unwrap();
            v.swap_remove(best_idx);
            dot_count -= 1;
            hits += 1;
            th -= beta;
        } else {
            // Blank paper -> drop dot at exact (x, y) & turn LEFT by alpha
            buckets.entry((bx, by)).or_default().push(Dot { x, y });
            dot_count += 1;
            th += alpha;
        }

        x += th.cos();
        y += th.sin();
        let r_now = (x * x + y * y).sqrt();
        if r_now > cur_max_r {
            cur_max_r = r_now;
        }
        if i == half {
            r_mid = r_now;
            max_r_first = cur_max_r;
        }
    }

    let r_end = (x * x + y * y).sqrt();
    let late_drift = (r_end - r_mid) / (half as f64);
    let breakout = if max_r_first > 0.1 {
        r_end / max_r_first
    } else {
        0.0
    };

    let kind = if cur_max_r < 35.0 {
        0 // compact trap / rosette
    } else if late_drift > 0.04 && max_r_first < 120.0 && r_end > 220.0 {
        3 // true continuous late-emergence highway!
    } else if late_drift > 0.04 && r_end > 180.0 {
        2 // true continuous highway!
    } else {
        1 // continuous cloud / diffusive
    };

    Res {
        alpha: alpha_deg,
        beta: beta_deg,
        r_mid,
        r_end,
        max_r_first,
        late_drift,
        breakout,
        dots: dot_count,
        hits,
        kind,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dot_r = args.get(1).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.45);
    let steps = args.get(2).and_then(|s| s.parse::<usize>().ok()).unwrap_or(20_000);
    let step_deg = args.get(3).and_then(|s| s.parse::<f64>().ok()).unwrap_or(2.0);
    let start = Instant::now();

    let mut pairs = Vec::new();
    let mut a = 15.0;
    while a <= 165.0 + 1e-9 {
        let mut b = 15.0;
        while b <= 165.0 + 1e-9 {
            pairs.push((a, b));
            b += step_deg;
        }
        a += step_deg;
    }
    let total = pairs.len();
    let next = Arc::new(AtomicUsize::new(0));
    let out = Arc::new(Mutex::new(Vec::with_capacity(total)));
    let pairs = Arc::new(pairs);

    println!("==================================================================");
    println!("  DiscoveryLab :: TRUE EUCLIDEAN Angle Ant (zero grid snapping!)");
    println!("  dot_r={} | steps={} | step_deg={}掳 | universes={}", dot_r, steps, step_deg, total);
    println!("==================================================================");

    let mut hs = Vec::new();
    for _ in 0..10 {
        let next = Arc::clone(&next);
        let out = Arc::clone(&out);
        let pairs = Arc::clone(&pairs);
        hs.push(thread::spawn(move || {
            let mut local = Vec::new();
            loop {
                let idx = next.fetch_add(1, Ordering::Relaxed);
                if idx >= pairs.len() { break; }
                let (a, b) = pairs[idx];
                local.push(sim_euclidean(a, b, dot_r, steps));
            }
            out.lock().unwrap().extend(local);
        }));
    }
    for h in hs { let _ = h.join(); }

    let mut res = out.lock().unwrap();
    let mut cnt = [0usize; 4];
    for r in res.iter() { cnt[r.kind as usize] += 1; }
    println!(
        "DONE in {:.2}s | traps/rosettes={} | clouds={} | HIGHWAYS={} | LATE-BREAKOUT={}",
        start.elapsed().as_secs_f64(), cnt[0], cnt[1], cnt[2], cnt[3]
    );

    let out_dir = PathBuf::from("results");
    let _ = fs::create_dir_all(&out_dir);
    let fname = format!("euclidean_r{:.2}_{}k.csv", dot_r, steps / 1000);
    let mut csv = String::from("alpha,beta,r_mid,r_end,max_r_first,late_drift,breakout,dots,hits,kind\n");
    for r in res.iter() {
        csv.push_str(&format!(
            "{:.1},{:.1},{:.2},{:.2},{:.2},{:.5},{:.3},{},{},{}\n",
            r.alpha, r.beta, r.r_mid, r.r_end, r.max_r_first, r.late_drift, r.breakout, r.dots, r.hits, r.kind
        ));
    }
    let _ = fs::write(out_dir.join(&fname), csv);

    // Print top escapes & most active rosettes (high hits, compact radius!)
    res.sort_by(|a, b| b.late_drift.partial_cmp(&a.late_drift).unwrap());
    println!("\nTop PURE-EUCLIDEAN Escapes / Highways (filtering trivial zero-hit arcs):");
    for r in res.iter().filter(|r| r.hits >= 50).take(20) {
        println!(
            "  alpha={:5.1}掳 beta={:5.1}掳 | r_mid={:6.1} -> r_end={:7.1} | drift={:.4} | hits={:5} | dots={:5} | break={:.2}x | k={}",
            r.alpha, r.beta, r.r_mid, r.r_end, r.late_drift, r.hits, r.dots, r.breakout, r.kind
        );
    }

    // Also show late breakouts specifically (even with moderate drift)
    let mut late: Vec<&Res> = res.iter().filter(|r| r.hits >= 200 && r.max_r_first < 120.0 && r.r_end > 160.0).collect();
    late.sort_by(|a, b| b.breakout.partial_cmp(&a.breakout).unwrap());
    println!("\nTop PURE-EUCLIDEAN LATE-EMERGENCE BREAKOUTS (hits>=200, trapped<120 first, then >160):");
    for r in late.iter().take(15) {
        println!(
            "  alpha={:5.1}掳 beta={:5.1}掳 | maxR1={:5.1} -> r_end={:6.1} | drift={:.4} | hits={:5} | break={:.2}x",
            r.alpha, r.beta, r.max_r_first, r.r_end, r.late_drift, r.hits, r.breakout
        );
    }
}
