use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

/// 3D GRID-FREE CHIRAL ANT in R^3!
///   State: position p in R^3, orthonormal frame (f=forward, u=up, v=right).
///   Dot interaction radius r (Euclidean 3D ball ||p - d|| < r).
///   Rule (zero grid, pure SO(3) + R^3):
///     If blank: drop dot at p; yaw(f, u) by +alpha; roll(u, v) by +gamma.
///     If ink:   remove nearest dot; yaw(f, u) by -beta; roll(u, v) by +gamma (or -gamma).
///     Advance:  p <- p + f.
///
/// Hunting for the FIRST spontaneous 3D chaos -> helical highway / 3D knot fossil!

#[derive(Clone, Copy)]
struct Vec3 { x: f64, y: f64, z: f64 }

impl Vec3 {
    #[inline(always)]
    fn dot(self, o: Self) -> f64 { self.x * o.x + self.y * o.y + self.z * o.z }
    #[inline(always)]
    fn cross(self, o: Self) -> Self {
        Self {
            x: self.y * o.z - self.z * o.y,
            y: self.z * o.x - self.x * o.z,
            z: self.x * o.y - self.y * o.x,
        }
    }
    #[inline(always)]
    fn norm(self) -> Self {
        let l = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt().max(1e-30);
        Self { x: self.x / l, y: self.y / l, z: self.z / l }
    }
    #[inline(always)]
    fn sub(self, o: Self) -> Self {
        Self { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z }
    }
    #[inline(always)]
    fn scale(self, s: f64) -> Self {
        Self { x: self.x * s, y: self.y * s, z: self.z * s }
    }
    #[inline(always)]
    fn add(self, o: Self) -> Self {
        Self { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z }
    }
}

struct Hit3D {
    variant: u8, // 0 = same-roll (+gamma/+gamma), 1 = anti-roll (+gamma/-gamma)
    alpha: f64,
    beta: f64,
    gamma: f64,
    max_r1: f64,
    r_end: f64,
    drift: f64,
    breakout: f64,
    period: usize,
    nw: usize,
    nb: usize,
    hits: usize,
    dots: usize,
    lock_step: usize,
    word: String,
    linearity: f64, // how straight vs curved the highway is (0..1)
}

fn sim3d(variant: u8, a_deg: f64, b_deg: f64, g_deg: f64, dot_r: f64, steps: usize) -> Option<Hit3D> {
    let ca = a_deg.to_radians().cos(); let sa = a_deg.to_radians().sin();
    let cb = b_deg.to_radians().cos(); let sb = (-b_deg).to_radians().sin();
    let cg = g_deg.to_radians().cos(); let sg = g_deg.to_radians().sin();
    let sg_b = if variant == 0 { sg } else { -sg };
    let r2 = dot_r * dot_r;
    let inv = 1.0 / dot_r;

    let mut p = Vec3 { x: 0.0, y: 0.0, z: 0.0 };
    let mut f = Vec3 { x: 1.0, y: 0.0, z: 0.0 };
    let mut u = Vec3 { x: 0.0, y: 1.0, z: 0.0 };
    let mut v = Vec3 { x: 0.0, y: 0.0, z: 1.0 };

    let mut bk: HashMap<(i32, i32, i32), Vec<Vec3>> = HashMap::with_capacity(2048);
    let mut hits = 0usize;
    let mut dots = 0usize;
    let mut cur_max = 0.0f64;
    let mut max_r1 = 0.0f64;
    let mut r_mid = 0.0f64;
    let mut p_mid = p;
    let mut p_q3 = p;
    let half = steps / 2;
    let q3 = (steps * 3) / 4;
    let tail_keep = 5000usize;
    let tail_start = steps - tail_keep;
    let mut tail = Vec::with_capacity(tail_keep);

    for i in 0..steps {
        let bx = (p.x * inv).floor() as i32;
        let by = (p.y * inv).floor() as i32;
        let bz = (p.z * inv).floor() as i32;

        let mut bd2 = r2;
        let mut bc = (0, 0, 0);
        let mut bi = usize::MAX;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let ck = (bx + dx, by + dy, bz + dz);
                    if let Some(vec) = bk.get(&ck) {
                        for (idx, d) in vec.iter().enumerate() {
                            let ddx = p.x - d.x;
                            let ddy = p.y - d.y;
                            let ddz = p.z - d.z;
                            let d2 = ddx * ddx + ddy * ddy + ddz * ddz;
                            if d2 < bd2 { bd2 = d2; bc = ck; bi = idx; }
                        }
                    }
                }
            }
        }

        let h: u8;
        if bi != usize::MAX {
            bk.get_mut(&bc).unwrap().swap_remove(bi);
            dots -= 1; hits += 1; h = b'B';
            // yaw(f, u) by -beta
            let nf = Vec3 { x: f.x * cb + u.x * sb, y: f.y * cb + u.y * sb, z: f.z * cb + u.z * sb };
            let nu = Vec3 { x: -f.x * sb + u.x * cb, y: -f.y * sb + u.y * cb, z: -f.z * sb + u.z * cb };
            f = nf;
            // roll(u, v)
            let nu2 = Vec3 { x: nu.x * cg + v.x * sg_b, y: nu.y * cg + v.y * sg_b, z: nu.z * cg + v.z * sg_b };
            let nv2 = Vec3 { x: -nu.x * sg_b + v.x * cg, y: -nu.y * sg_b + v.y * cg, z: -nu.z * sg_b + v.z * cg };
            u = nu2; v = nv2;
        } else {
            bk.entry((bx, by, bz)).or_default().push(p);
            dots += 1; h = b'W';
            let nf = Vec3 { x: f.x * ca + u.x * sa, y: f.y * ca + u.y * sa, z: f.z * ca + u.z * sa };
            let nu = Vec3 { x: -f.x * sa + u.x * ca, y: -f.y * sa + u.y * ca, z: -f.z * sa + u.z * ca };
            f = nf;
            let nu2 = Vec3 { x: nu.x * cg + v.x * sg, y: nu.y * cg + v.y * sg, z: nu.z * cg + v.z * sg };
            let nv2 = Vec3 { x: -nu.x * sg + v.x * cg, y: -nu.y * sg + v.y * cg, z: -nu.z * sg + v.z * cg };
            u = nu2; v = nv2;
        }

        if i & 127 == 127 {
            f = f.norm();
            u = u.sub(f.scale(u.dot(f))).norm();
            v = f.cross(u).norm();
        }
        p = p.add(f);
        let r = (p.x * p.x + p.y * p.y + p.z * p.z).sqrt();
        if r > cur_max { cur_max = r; }
        if i == half { max_r1 = cur_max; r_mid = r; p_mid = p; }
        if i == q3 { p_q3 = p; }
        if i >= tail_start { tail.push(h); }
    }

    let r_end = (p.x * p.x + p.y * p.y + p.z * p.z).sqrt();
    let drift = (r_end - r_mid) / (half as f64);
    let breakout = r_end / (max_r1 + 1.0);
    // Filter for genuine non-trivial 3D chaos -> highway!
    if hits < 300 || dots < 40 || max_r1 > 80.0 || r_end < 120.0 || drift < 0.015 {
        return None;
    }
    // Check linearity of second half (dist(p_mid, p_end) vs sum of quarter chords)
    let d1 = p_q3.sub(p_mid); let l1 = (d1.dot(d1)).sqrt();
    let d2 = p.sub(p_q3); let l2 = (d2.dot(d2)).sqrt();
    let dt = p.sub(p_mid); let lt = (dt.dot(dt)).sqrt();
    let linearity = lt / (l1 + l2 + 1e-9);

    let mut period = 0usize;
    for pr in 2..=600 {
        let mut ok = true;
        for j in 0..2000 {
            if tail[j] != tail[j + pr] { ok = false; break; }
        }
        if ok { period = pr; break; }
    }
    if period < 10 { return None; }
    let word_bytes = &tail[(tail.len() - period)..];
    let nw = word_bytes.iter().filter(|&&c| c == b'W').count();
    let nb = period - nw;
    Some(Hit3D {
        variant, alpha: a_deg, beta: b_deg, gamma: g_deg,
        max_r1, r_end, drift, breakout, period, nw, nb, hits, dots, lock_step: 0,
        word: String::from_utf8_lossy(word_bytes).to_string(),
        linearity,
    })
}

fn main() {
    let start = Instant::now();
    let mut jobs = Vec::new();
    // Test larger 3D ball radii just below step length 1.0 so re-collisions actually occur in R^3!
    let radii = [0.68, 0.80, 0.90, 0.96];
    let alphas = [45.0, 60.0, 72.0, 80.0, 90.0, 100.0, 108.0, 120.0, 135.0];
    let betas  = [45.0, 60.0, 72.0, 80.0, 90.0, 100.0, 108.0, 120.0, 135.0];
    let gammas = [15.0, 30.0, 45.0, 60.0, 72.0, 90.0, 120.0, 135.0];
    for &rr in &radii {
        for &var in &[0u8, 1u8] {
            for &a in &alphas {
                for &b in &betas {
                    for &g in &gammas {
                        jobs.push((rr, var, a, b, g));
                    }
                }
            }
        }
    }
    println!("=========================================================================");
    println!("  DiscoveryLab :: 3D GRID-FREE CHIRAL ANT CENSUS (dot_r in 0.68..0.96)");
    println!("  Scanning {} 3D universes x 35,000 steps", jobs.len());
    println!("=========================================================================");

    let next = Arc::new(AtomicUsize::new(0));
    let jobs = Arc::new(jobs);
    let hits = Arc::new(Mutex::new(Vec::<(f64, Hit3D)>::new()));
    let mut hs = Vec::new();
    for _ in 0..12 {
        let next = Arc::clone(&next);
        let jobs = Arc::clone(&jobs);
        let hits = Arc::clone(&hits);
        hs.push(thread::spawn(move || {
            loop {
                let idx = next.fetch_add(1, Ordering::Relaxed);
                if idx >= jobs.len() { break; }
                let (rr, var, a, b, g) = jobs[idx];
                if let Some(h) = sim3d(var, a, b, g, rr, 35_000) {
                    hits.lock().unwrap().push((rr, h));
                }
            }
        }));
    }
    for h in hs { let _ = h.join(); }

    let mut list = hits.lock().unwrap();
    list.sort_by(|a, b| b.1.breakout.partial_cmp(&a.1.breakout).unwrap());
    let _ = fs::create_dir_all("results");
    let mut csv = String::from("dot_r,variant,alpha,beta,gamma,period,nw,nb,max_r1,r_end,drift,breakout,linearity,hits,dots,word\n");
    for (rr, h) in list.iter() {
        let _ = h.lock_step;
        csv.push_str(&format!(
            "{:.2},{},{:.1},{:.1},{:.1},{},{},{},{:.1},{:.1},{:.5},{:.2},{:.4},{},{},{}\n",
            rr, h.variant, h.alpha, h.beta, h.gamma, h.period, h.nw, h.nb,
            h.max_r1, h.r_end, h.drift, h.breakout, h.linearity, h.hits, h.dots, h.word
        ));
    }
    let _ = fs::write(PathBuf::from("results\\ant3d_highways_r068_096.csv"), csv);

    println!("DONE in {:.2}s | Found {} NON-TRIVIAL 3D CHAOS->HIGHWAY UNIVERSES!\n",
        start.elapsed().as_secs_f64(), list.len());
    for (rr, h) in list.iter().take(25) {
        println!(
            "  r={:.2} v={} ({:5.1}掳,{:5.1}掳,纬={:5.1}掳) | P={:3} W/B={:3}/{:3} | maxR1={:4.1}->rEnd={:6.1} | drift={:.4} | lin={:.3} | {:5.1}x | dots={}",
            rr, h.variant, h.alpha, h.beta, h.gamma, h.period, h.nw, h.nb,
            h.max_r1, h.r_end, h.drift, h.linearity, h.breakout, h.dots
        );
    }
}
