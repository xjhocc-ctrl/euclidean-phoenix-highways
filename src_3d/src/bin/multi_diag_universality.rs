use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

/// Multi-diagonal universality sweep testing whether 90%+ single-attractor fossilization
/// is a GENERAL law across Delta_0 in {+12°, +18°, +22.5°, -36°}!

#[derive(Clone, Copy)]
struct Dot { x: f64, y: f64 }

fn minimal_period(s: &[u8]) -> usize {
    let n = s.len();
    for p in 1..=n {
        if n % p == 0 && (p..n).all(|i| s[i] == s[i - p]) { return p; }
    }
    n
}

fn run_pair(a_deg: f64, b_deg: f64, steps: usize) -> Option<(usize, usize, String, usize, f64)> {
    let alpha = a_deg.to_radians(); let beta = b_deg.to_radians();
    let dot_r = 0.45f64; let r2 = dot_r * dot_r; let inv = 1.0 / dot_r;
    let mut x = 0.0f64; let mut y = 0.0f64; let mut th = 0.0f64;
    let mut bk: HashMap<(i32, i32), Vec<Dot>> = HashMap::with_capacity(32768);
    let mut dots = 0usize; let mut max_r = 0.0f64;
    let mut check_at = 250_000usize;
    let mut checking = false;
    let mut rx = 0.0; let mut ry = 0.0; let mut rth = 0.0; let mut rd = 0usize;
    let mut cs = 0usize; let mut buf = Vec::with_capacity(1024);

    for i in 1..=steps {
        let bx = (x * inv).floor() as i32; let by = (y * inv).floor() as i32;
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
                return Some((buf.len(), buf.len() / sp, String::from_utf8_lossy(&buf[..sp]).to_string(), dots, max_r));
            }
            if p >= 1200 { checking = false; check_at += 250_000; }
        }
    }
    None
}

fn canonical_cycle(s: &str) -> String {
    let ss = format!("{}{}", s, s);
    let n = s.len();
    let mut best = s.to_string();
    for i in 1..n {
        let cand = &ss[i..(i + n)];
        if cand < best.as_str() { best = cand.to_string(); }
    }
    best
}

fn sweep_diag(label: &str, a0: f64, b0: f64) {
    let t0 = Instant::now();
    let deltas: Vec<f64> = vec![
        -0.40, -0.30, -0.20, -0.15, -0.10, -0.07, -0.05, -0.03, -0.02, -0.01,
        0.01, 0.02, 0.03, 0.05, 0.07, 0.10, 0.15, 0.20, 0.30, 0.40,
    ];
    let jobs = Arc::new(deltas);
    let next = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counts = Arc::new(Mutex::new(HashMap::<String, usize>::new()));
    let alive = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let max_seen = Arc::new(Mutex::new(0.0f64));
    let mut hs = Vec::new();
    for _ in 0..10 {
        let jobs = Arc::clone(&jobs);
        let next = Arc::clone(&next);
        let counts = Arc::clone(&counts);
        let alive = Arc::clone(&alive);
        let max_seen = Arc::clone(&max_seen);
        hs.push(thread::spawn(move || {
            loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= jobs.len() { break; }
                let d = jobs[i];
                match run_pair(a0 + d, b0 + d, 5_000_000) {
                    Some((p, fold, sub, _dots, mr)) => {
                        let key = format!("P={} ({}x{}) {}", p, fold, sub.len(), canonical_cycle(&sub));
                        *counts.lock().unwrap().entry(key).or_insert(0) += 1;
                        let mut ms = max_seen.lock().unwrap();
                        if mr > *ms { *ms = mr; }
                    }
                    None => { alive.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
                }
            }
        }));
    }
    for h in hs { let _ = h.join(); }
    let c = counts.lock().unwrap();
    let al = alive.load(std::sync::atomic::Ordering::Relaxed);
    let mut items: Vec<(&String, &usize)> = c.iter().collect();
    items.sort_by(|a, b| b.1.cmp(a.1));
    println!("\n=== DIAGONAL {} ({}°, {}°, Δ₀={:+}°) — 20 shifts x 5M steps ({:.2}s) ===",
        label, a0, b0, a0 - b0, t0.elapsed().as_secs_f64());
    println!("  Fossilized: {}/20 | Alive: {}/20 | maxR_fossil={:.1}", 20 - al, al, *max_seen.lock().unwrap());
    for (k, v) in items.iter().take(5) {
        println!("    {:2}/20 -> {}", v, k);
    }
}

fn main() {
    sweep_diag("+12°_decagon", 125.0, 113.0);
    sweep_diag("+18°_pentagram", 131.0, 113.0);
    sweep_diag("+22.5°_square", 123.5, 101.0);
    sweep_diag("-36°_dipolar", 77.0, 113.0);
}
