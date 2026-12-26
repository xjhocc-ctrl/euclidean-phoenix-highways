use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

/// Massive parallel census hunting for BALANCED {n/k} STAR-POLYGON FOSSIL CLOCKWORKS
/// along resonant diagonals alpha - beta = Delta_0 = 360*k/n (plus non-integer shift delta)!
///
/// Hypothesis (generalizing our W_60 = (BBBBWBWWBWWW)^5 discovery on alpha - beta = 24掳):
///   Whenever alpha - beta is an exact rational submultiple of 360掳, unbalanced highways curve
///   into giant Phoenix Petals, collide with their own history, and eventually freeze into
///   exact balanced (W == B) n-fold rotational clockwork loops!

#[derive(Clone, Copy)]
struct Dot { x: f64, y: f64 }

struct Fossil {
    delta0_deg: f64,
    alpha: f64,
    beta: f64,
    step_found: usize,
    max_r: f64,
    dots: usize,
    period: usize,
    nw: usize,
    nb: usize,
    sub_period: usize,
    fold: usize,
    net_turn_sub: f64,
    word: String,
    err_pos: f64,
}

fn minimal_period(s: &[u8]) -> usize {
    let n = s.len();
    for p in 1..=n {
        if n % p == 0 {
            let mut ok = true;
            for i in p..n {
                if s[i] != s[i - p] { ok = false; break; }
            }
            if ok { return p; }
        }
    }
    n
}

fn run_one(delta0: f64, a_deg: f64, b_deg: f64, dot_r: f64, max_steps: usize) -> Option<Fossil> {
    let alpha = a_deg.to_radians();
    let beta = b_deg.to_radians();
    let r2 = dot_r * dot_r;
    let inv = 1.0 / dot_r;
    let mut x = 0.0f64; let mut y = 0.0f64; let mut th = 0.0f64;
    let mut bk: HashMap<(i32, i32), Vec<Dot>> = HashMap::with_capacity(65536);
    let mut dots = 0usize;
    let mut max_r = 0.0f64;

    // Periodic checkpoint check every 500,000 steps (detect ANY exact loop up to P <= 2000!)
    let mut check_at = 500_000usize;
    let mut checking = false;
    let mut ref_x = 0.0; let mut ref_y = 0.0; let mut ref_th = 0.0; let mut ref_d = 0usize;
    let mut check_start = 0usize;
    let mut buf: Vec<u8> = Vec::with_capacity(2048);

    for i in 1..=max_steps {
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
        let h: u8;
        if bi != usize::MAX {
            bk.get_mut(&bc).unwrap().swap_remove(bi);
            dots -= 1; th -= beta; h = b'B';
        } else {
            bk.entry((bx, by)).or_default().push(Dot { x, y });
            dots += 1; th += alpha; h = b'W';
        }
        x += th.cos(); y += th.sin();
        let r = (x * x + y * y).sqrt();
        if r > max_r { max_r = r; }

        if i == check_at && !checking {
            checking = true;
            ref_x = x; ref_y = y; ref_th = th; ref_d = dots;
            check_start = i;
            buf.clear();
        } else if checking {
            buf.push(h);
            let p = i - check_start;
            let d = (x - ref_x).hypot(y - ref_y);
            let dth = ((th - ref_th).to_degrees()).rem_euclid(360.0);
            let dth_err = dth.min(360.0 - dth);
            if p >= 2 && d < 1e-4 && dth_err < 1e-3 && dots == ref_d {
                let nw = buf.iter().filter(|&&c| c == b'W').count();
                let nb = buf.len() - nw;
                let sub_p = minimal_period(&buf);
                let fold = buf.len() / sub_p;
                let sub_w = buf[..sub_p].iter().filter(|&&c| c == b'W').count();
                let sub_b = sub_p - sub_w;
                let net_sub = (sub_w as f64) * a_deg - (sub_b as f64) * b_deg;
                return Some(Fossil {
                    delta0_deg: delta0,
                    alpha: a_deg,
                    beta: b_deg,
                    step_found: check_start,
                    max_r,
                    dots,
                    period: buf.len(),
                    nw,
                    nb,
                    sub_period: sub_p,
                    fold,
                    net_turn_sub: net_sub,
                    word: String::from_utf8_lossy(&buf[..sub_p]).to_string(),
                    err_pos: d,
                });
            }
            if p >= 2000 {
                checking = false;
                check_at += 500_000;
            }
        }
    }
    None
}

fn main() {
    let start = Instant::now();
    // Sweep resonant differences Delta_0 = alpha - beta (deg), probing several alpha values on each line!
    let deltas: Vec<f64> = vec![
        -90.0, -72.0, -60.0, -45.0, -36.0, -30.0, -24.0, -20.0, -18.0, -15.0,
        0.0,
        12.0, 15.0, 18.0, 20.0, 22.5, 24.0, 30.0, 36.0, 40.0, 45.0, 60.0, 72.0, 90.0, 108.0, 120.0,
    ];
    let mut jobs: Vec<(f64, f64, f64)> = Vec::new();
    for &d0 in &deltas {
        for &b_base in &[23.03, 37.05, 53.07, 67.02, 79.05, 93.05, 101.03, 113.07] {
            let b = b_base;
            let a = b + d0;
            if a >= 15.0 && a <= 165.0 && b >= 15.0 && b <= 165.0 {
                jobs.push((d0, a, b));
            }
        }
    }
    // Also explicitly include our known (117.05, 93.05) and (117.02, 93.02) and defective classic Langton
    jobs.push((24.0, 117.05, 93.05));
    jobs.push((24.0, 117.02, 93.02));
    jobs.push((0.0, 90.05, 90.05));
    jobs.push((-24.0, 93.05, 117.05));

    let total = jobs.len();
    println!("=========================================================================");
    println!("  DiscoveryLab :: STAR-POLYGON FOSSIL CLOCKWORK CENSUS");
    println!("  Testing {} resonant-diagonal pairs x 5,000,000 steps (r=0.45)", total);
    println!("=========================================================================");

    let next = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let jobs = Arc::new(jobs);
    let found = Arc::new(Mutex::new(Vec::<Fossil>::new()));

    let mut hs = Vec::new();
    for _ in 0..12 {
        let next = Arc::clone(&next);
        let jobs = Arc::clone(&jobs);
        let found = Arc::clone(&found);
        hs.push(thread::spawn(move || {
            loop {
                let idx = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if idx >= jobs.len() { break; }
                let (d0, a, b) = jobs[idx];
                if let Some(f) = run_one(d0, a, b, 0.45, 5_000_000) {
                    println!(
                        "  *** FOSSIL! 螖鈧€={:+6.1}掳 | ({:6.2}掳, {:6.2}掳) | P={:4} ({}-fold x {}) | W/B={}/{} | 螖胃_sub={:+7.2}掳 | maxR={:6.1} | dots={:6} | sub={} ***",
                        f.delta0_deg, f.alpha, f.beta, f.period, f.fold, f.sub_period,
                        f.nw, f.nb, f.net_turn_sub, f.max_r, f.dots, f.word
                    );
                    found.lock().unwrap().push(f);
                }
            }
        }));
    }
    for h in hs { let _ = h.join(); }

    let mut list = found.lock().unwrap();
    list.sort_by(|a, b| a.delta0_deg.partial_cmp(&b.delta0_deg).unwrap().then(a.period.cmp(&b.period)));
    let _ = fs::create_dir_all("data");
    let mut csv = String::from("delta0_deg,alpha,beta,step_found,max_r,dots,period,nw,nb,fold,sub_period,net_turn_sub,err_pos,sub_word\n");
    for f in list.iter() {
        csv.push_str(&format!(
            "{:.3},{:.3},{:.3},{},{:.1},{},{},{},{},{},{},{:.4},{:.2e},{}\n",
            f.delta0_deg, f.alpha, f.beta, f.step_found, f.max_r, f.dots,
            f.period, f.nw, f.nb, f.fold, f.sub_period, f.net_turn_sub, f.err_pos, f.word
        ));
    }
    let _ = fs::write(PathBuf::from("data\\star_fossils.csv"), csv);
    println!("=========================================================================");
    println!("  DONE in {:.2}s | Found {} EXACT STAR-POLYGON FOSSIL CLOCKWORKS!", start.elapsed().as_secs_f64(), list.len());
    println!("=========================================================================");
}
