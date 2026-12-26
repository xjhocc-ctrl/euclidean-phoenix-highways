use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

/// Multi-radius Euclidean Highway Census across dot_r in [0.30, 0.35, 0.40, 0.50, 0.55, 0.60]
/// Discovers genuine chaos->highway attractors outside r=0.45!

#[derive(Clone, Copy)]
struct Dot { x: f64, y: f64 }

struct Hit {
    dot_r: f64,
    alpha: f64,
    beta: f64,
    max_r1: f64,
    r_end: f64,
    drift: f64,
    breakout: f64,
    period: usize,
    nw: usize,
    nb: usize,
    dth_deg: f64,
    lock_step: usize,
}

fn check_one(dot_r: f64, a_deg: f64, b_deg: f64, steps: usize) -> Option<Hit> {
    let alpha = a_deg.to_radians();
    let beta = b_deg.to_radians();
    let r2 = dot_r * dot_r;
    let inv = 1.0 / dot_r;
    let mut x = 0.0f64; let mut y = 0.0f64; let mut th = 0.0f64;
    let mut bk: HashMap<(i32, i32), Vec<Dot>> = HashMap::with_capacity(2048);
    let mut hits = 0usize;
    let mut cur_max = 0.0f64;
    let mut max_r1 = 0.0f64;
    let mut r_mid = 0.0f64;
    let half = steps / 2;
    let tail_keep = 6000usize;
    let tail_start = steps - tail_keep;
    let mut tail = Vec::with_capacity(tail_keep);

    for i in 0..steps {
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
            hits += 1; th -= beta; h = 1;
        } else {
            bk.entry((bx, by)).or_default().push(Dot { x, y });
            th += alpha; h = 0;
        }
        x += th.cos(); y += th.sin();
        let r = (x * x + y * y).sqrt();
        if r > cur_max { cur_max = r; }
        if i == half { max_r1 = cur_max; r_mid = r; }
        if i >= tail_start { tail.push(h); }
    }
    let r_end = (x * x + y * y).sqrt();
    let drift = (r_end - r_mid) / (half as f64);
    let breakout = r_end / (max_r1 + 1.0);
    // Filter for NON-TRIVIAL chaos -> highway (trapped < 95 in first half, escapes to > 180, plenty of hits)
    if hits < 500 || max_r1 > 95.0 || r_end < 180.0 || drift < 0.012 {
        return None;
    }
    // Find exact period P in tail
    let mut period = 0usize;
    for p in 2..=800 {
        let mut ok = true;
        for j in 0..2400 {
            if tail[j] != tail[j + p] { ok = false; break; }
        }
        if ok { period = p; break; }
    }
    if period < 12 { return None; } // skip tiny trivial ping-pongs
    let mut nw = 0usize;
    for &c in &tail[(tail.len() - period)..] {
        if c == 0 { nw += 1; }
    }
    let nb = period - nw;
    let dth_deg = (nw as f64) * a_deg - (nb as f64) * b_deg;
    Some(Hit {
        dot_r, alpha: a_deg, beta: b_deg, max_r1, r_end, drift, breakout,
        period, nw, nb, dth_deg, lock_step: 0,
    })
}

fn main() {
    let start = Instant::now();
    let radii = [0.30, 0.35, 0.40, 0.50, 0.55, 0.60];
    let mut jobs = Vec::new();
    for &rr in &radii {
        let mut a = 15.0;
        while a <= 165.0 + 1e-9 {
            let mut b = 15.0;
            while b <= 165.0 + 1e-9 {
                jobs.push((rr, a, b));
                b += 2.0;
            }
            a += 2.0;
        }
    }
    println!("=========================================================================");
    println!("  DiscoveryLab :: MULTI-RADIUS EUCLIDEAN HIGHWAY CENSUS");
    println!("  Scanning {} (r, alpha, beta) universes x 45,000 steps", jobs.len());
    println!("=========================================================================");
    let next = Arc::new(AtomicUsize::new(0));
    let jobs = Arc::new(jobs);
    let hits = Arc::new(Mutex::new(Vec::<Hit>::new()));
    let mut hs = Vec::new();
    for _ in 0..12 {
        let next = Arc::clone(&next);
        let jobs = Arc::clone(&jobs);
        let hits = Arc::clone(&hits);
        hs.push(thread::spawn(move || {
            loop {
                let idx = next.fetch_add(1, Ordering::Relaxed);
                if idx >= jobs.len() { break; }
                let (rr, a, b) = jobs[idx];
                if let Some(h) = check_one(rr, a, b, 45_000) {
                    hits.lock().unwrap().push(h);
                }
            }
        }));
    }
    for h in hs { let _ = h.join(); }
    let mut list = hits.lock().unwrap();
    list.sort_by(|a, b| b.breakout.partial_cmp(&a.breakout).unwrap());
    let mut csv = String::from("dot_r,alpha,beta,max_r1,r_end,drift,breakout,period,nw,nb,dth_deg\n");
    for h in list.iter() {
        let _ = h.lock_step;
        csv.push_str(&format!(
            "{:.2},{:.1},{:.1},{:.1},{:.1},{:.5},{:.2},{},{},{},{:.2}\n",
            h.dot_r, h.alpha, h.beta, h.max_r1, h.r_end, h.drift, h.breakout,
            h.period, h.nw, h.nb, h.dth_deg
        ));
    }
    let _ = fs::write(PathBuf::from("data\\multiradius_highways.csv"), csv);
    println!("DONE in {:.2}s | Found {} NON-TRIVIAL late-emergence Euclidean highways across 6 radii!\n",
        start.elapsed().as_secs_f64(), list.len());
    for h in list.iter().take(25) {
        println!(
            "  r={:.2} ({:5.1}掳,{:5.1}掳) | P={:3} W/B={:3}/{:3} | 螖胃={:8.1}掳 | maxR1={:4.1}->rEnd={:6.1} | drift={:.4} | {:5.1}x",
            h.dot_r, h.alpha, h.beta, h.period, h.nw, h.nb, h.dth_deg, h.max_r1, h.r_end, h.drift, h.breakout
        );
    }
}
