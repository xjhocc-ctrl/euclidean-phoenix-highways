use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

/// Universality test along the resonant diagonal alpha - beta = 24°:
/// Tests 32 values of delta in [-0.40, +0.40] for (117+delta, 93+delta) x 10M steps!
/// Measures what fraction freeze into {5/2} W_60 = (BWWWBBBBWBWW)^5 vs other fossils vs stay alive!

#[derive(Clone, Copy)]
struct Dot { x: f64, y: f64 }

fn minimal_period(s: &[u8]) -> usize {
    let n = s.len();
    for p in 1..=n {
        if n % p == 0 && (p..n).all(|i| s[i] == s[i - p]) {
            return p;
        }
    }
    n
}

fn test_delta(delta: f64, steps: usize) -> (f64, String, usize, usize, f64) {
    let a_deg = 117.0 + delta;
    let b_deg = 93.0 + delta;
    let dot_r = 0.45f64;
    let alpha = a_deg.to_radians();
    let beta = b_deg.to_radians();
    let r2 = dot_r * dot_r;
    let inv = 1.0 / dot_r;
    let mut x = 0.0f64; let mut y = 0.0f64; let mut th = 0.0f64;
    let mut bk: HashMap<(i32, i32), Vec<Dot>> = HashMap::with_capacity(65536);
    let mut dots = 0usize;
    let mut max_r = 0.0f64;

    let mut check_at = 250_000usize;
    let mut checking = false;
    let mut rx = 0.0; let mut ry = 0.0; let mut rth = 0.0; let mut rd = 0usize;
    let mut cs = 0usize;
    let mut buf = Vec::with_capacity(2048);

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
            checking = true; rx = x; ry = y; rth = th; rd = dots; cs = i; buf.clear();
        } else if checking {
            buf.push(h);
            let p = i - cs;
            let d = (x - rx).hypot(y - ry);
            let dt = ((th - rth).to_degrees()).rem_euclid(360.0);
            if p >= 2 && d < 1e-4 && dt.min(360.0 - dt) < 1e-3 && dots == rd {
                let sp = minimal_period(&buf);
                let fold = buf.len() / sp;
                let sub = String::from_utf8_lossy(&buf[..sp]).to_string();
                let label = format!("P={} ({}x{}) {}", buf.len(), fold, sp, sub);
                return (delta, label, cs, dots, max_r);
            }
            if p >= 1500 { checking = false; check_at += 250_000; }
        }
    }
    (delta, "ALIVE_AT_10M".into(), steps, dots, max_r)
}

fn main() {
    let t0 = Instant::now();
    let deltas: Vec<f64> = vec![
        -0.40, -0.30, -0.25, -0.20, -0.15, -0.12, -0.10, -0.08, -0.06, -0.05, -0.04, -0.03, -0.02, -0.01,
        0.01, 0.02, 0.03, 0.04, 0.05, 0.06, 0.08, 0.10, 0.12, 0.15, 0.20, 0.25, 0.30, 0.40, 0.50, 0.60, 0.80, 1.00,
    ];
    println!("=== UNIVERSALITY SWEEP ON α − β = 24°: (117+δ, 93+δ) x 10M steps ===");
    let out = Arc::new(Mutex::new(Vec::new()));
    let next = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let deltas = Arc::new(deltas);
    let mut hs = Vec::new();
    for _ in 0..12 {
        let out = Arc::clone(&out);
        let next = Arc::clone(&next);
        let deltas = Arc::clone(&deltas);
        hs.push(thread::spawn(move || {
            loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= deltas.len() { break; }
                let res = test_delta(deltas[i], 10_000_000);
                out.lock().unwrap().push(res);
            }
        }));
    }
    for h in hs { let _ = h.join(); }
    let mut v = out.lock().unwrap();
    v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut p60 = 0usize; let mut other = 0usize; let mut alive = 0usize;
    for (d, lbl, step, dots, max_r) in v.iter() {
        if lbl.starts_with("P=60 (5x12)") { p60 += 1; }
        else if lbl == "ALIVE_AT_10M" { alive += 1; }
        else { other += 1; }
        println!("  δ={:+5.2}° | ({:6.2}°, {:6.2}°) | step={:8} | dots={:7} | maxR={:6.1} | {}",
            d, 117.0 + d, 93.0 + d, step, dots, max_r, lbl);
    }
    println!("\nDONE in {:.2}s | {}/{} -> {{5/2}} P=60!! | other fossils={} | alive={}",
        t0.elapsed().as_secs_f64(), p60, v.len(), other, alive);
}
