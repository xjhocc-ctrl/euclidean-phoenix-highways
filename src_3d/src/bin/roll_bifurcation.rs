use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

/// High-resolution 3D chiral roll bifurcation sweep:
///   gamma in [0.00掳, 6.00掳] (step 0.05掳, 121 points per base rule!)
///   Base rules: (90,90), (117,93), (73,125) at dot_r = 0.45, steps = 80,000.
/// Maps exact mode-locked period tongues P(gamma), period-tripling, and vertical climb |z|max!

#[derive(Clone, Copy)]
struct Vec3 { x: f64, y: f64, z: f64 }
impl Vec3 {
    #[inline(always)] fn dot(self, o: Self) -> f64 { self.x*o.x + self.y*o.y + self.z*o.z }
    #[inline(always)] fn cross(self, o: Self) -> Self {
        Self { x: self.y*o.z - self.z*o.y, y: self.z*o.x - self.x*o.z, z: self.x*o.y - self.y*o.x }
    }
    #[inline(always)] fn norm(self) -> Self {
        let l = (self.x*self.x + self.y*self.y + self.z*self.z).sqrt().max(1e-30);
        Self { x: self.x/l, y: self.y/l, z: self.z/l }
    }
    #[inline(always)] fn sub(self, o: Self) -> Self { Self { x: self.x-o.x, y: self.y-o.y, z: self.z-o.z } }
    #[inline(always)] fn scale(self, s: f64) -> Self { Self { x: self.x*s, y: self.y*s, z: self.z*s } }
    #[inline(always)] fn add(self, o: Self) -> Self { Self { x: self.x+o.x, y: self.y+o.y, z: self.z+o.z } }
}

fn minimal_period_tail(tail: &[u8]) -> usize {
    let n = tail.len();
    for p in 2..=700 {
        let mut ok = true;
        for j in 0..(n - p).min(2400) {
            if tail[j] != tail[j + p] { ok = false; break; }
        }
        if ok { return p; }
    }
    0
}

fn sim_one(a_deg: f64, b_deg: f64, g_deg: f64, dot_r: f64, steps: usize) -> (f64, usize, f64, f64, f64, usize) {
    let ca = a_deg.to_radians().cos(); let sa = a_deg.to_radians().sin();
    let cb = b_deg.to_radians().cos(); let sb = (-b_deg).to_radians().sin();
    let cg = g_deg.to_radians().cos(); let sg = g_deg.to_radians().sin();
    let r2 = dot_r * dot_r; let inv = 1.0 / dot_r;

    let mut p = Vec3 { x: 0.0, y: 0.0, z: 0.0 };
    let mut f = Vec3 { x: 1.0, y: 0.0, z: 0.0 };
    let mut u = Vec3 { x: 0.0, y: 1.0, z: 0.0 };
    let mut v = Vec3 { x: 0.0, y: 0.0, z: 1.0 };
    let mut bk: HashMap<(i32, i32, i32), Vec<Vec3>> = HashMap::with_capacity(4096);
    let mut dots = 0usize;
    let mut max_r = 0.0f64;
    let mut max_z = 0.0f64;
    let tail_keep = 5000usize;
    let tail_start = steps - tail_keep;
    let mut tail = Vec::with_capacity(tail_keep);

    for i in 0..steps {
        let bx = (p.x * inv).floor() as i32;
        let by = (p.y * inv).floor() as i32;
        let bz = (p.z * inv).floor() as i32;
        let mut bd2 = r2; let mut bc = (0, 0, 0); let mut bi = usize::MAX;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let ck = (bx + dx, by + dy, bz + dz);
                    if let Some(vec) = bk.get(&ck) {
                        for (idx, d) in vec.iter().enumerate() {
                            let d2 = (p.x - d.x).powi(2) + (p.y - d.y).powi(2) + (p.z - d.z).powi(2);
                            if d2 < bd2 { bd2 = d2; bc = ck; bi = idx; }
                        }
                    }
                }
            }
        }
        let h: u8;
        let (yc, ys) = if bi != usize::MAX {
            bk.get_mut(&bc).unwrap().swap_remove(bi);
            dots -= 1; h = 1; (cb, sb)
        } else {
            bk.entry((bx, by, bz)).or_default().push(p);
            dots += 1; h = 0; (ca, sa)
        };
        let nf = Vec3 { x: f.x*yc + u.x*ys, y: f.y*yc + u.y*ys, z: f.z*yc + u.z*ys };
        let nu = Vec3 { x: -f.x*ys + u.x*yc, y: -f.y*ys + u.y*yc, z: -f.z*ys + u.z*yc };
        f = nf;
        let nu2 = Vec3 { x: nu.x*cg + v.x*sg, y: nu.y*cg + v.y*sg, z: nu.z*cg + v.z*sg };
        let nv2 = Vec3 { x: -nu.x*sg + v.x*cg, y: -nu.y*sg + v.y*cg, z: -nu.z*sg + v.z*cg };
        u = nu2; v = nv2;
        if i & 127 == 127 {
            f = f.norm();
            u = u.sub(f.scale(u.dot(f))).norm();
            v = f.cross(u).norm();
        }
        p = p.add(f);
        let r = (p.x*p.x + p.y*p.y + p.z*p.z).sqrt();
        if r > max_r { max_r = r; }
        if p.z.abs() > max_z { max_z = p.z.abs(); }
        if i >= tail_start { tail.push(h); }
    }
    let period = minimal_period_tail(&tail);
    let r_end = (p.x*p.x + p.y*p.y + p.z*p.z).sqrt();
    (g_deg, period, r_end, max_r, max_z, dots)
}

fn sweep_rule(name: &str, a: f64, b: f64) {
    let t0 = Instant::now();
    let mut gammas = Vec::new();
    let mut g = 0.0f64;
    while g <= 6.00 + 1e-9 { gammas.push((g * 100.0).round() / 100.0); g += 0.05; }
    let jobs = Arc::new(gammas);
    let next = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let out = Arc::new(Mutex::new(Vec::new()));
    let mut hs = Vec::new();
    for _ in 0..12 {
        let jobs = Arc::clone(&jobs);
        let next = Arc::clone(&next);
        let out = Arc::clone(&out);
        hs.push(thread::spawn(move || {
            loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= jobs.len() { break; }
                out.lock().unwrap().push(sim_one(a, b, jobs[i], 0.45, 80_000));
            }
        }));
    }
    for h in hs { let _ = h.join(); }
    let mut res = out.lock().unwrap();
    res.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());

    let mut csv = String::from("gamma,period,r_end,max_r,max_z,dots\n");
    let mut period_counts: HashMap<usize, usize> = HashMap::new();
    for &(gg, pr, re, mr, mz, d) in res.iter() {
        csv.push_str(&format!("{:.2},{},{:.2},{:.2},{:.2},{}\n", gg, pr, re, mr, mz, d));
        *period_counts.entry(pr).or_insert(0) += 1;
    }
    let _ = fs::create_dir_all("results");
    let _ = fs::write(PathBuf::from("results").join(format!("bifurc_{}.csv", name)), csv);

    let mut top: Vec<(usize, usize)> = period_counts.into_iter().filter(|&(p, _)| p > 0).collect();
    top.sort_by(|a, b| b.1.cmp(&a.1));
    println!("=========================================================================");
    println!("  3D ROLL BIFURCATION :: {} ({}掳, {}掳) 纬鈭圼0掳,6掳] (121 pts, 80k steps, {:.2}s)", name, a, b, t0.elapsed().as_secs_f64());
    let locked = top.iter().map(|(_, c)| *c).sum::<usize>();
    println!("  Mode-locked: {}/121 ({:.1}%) | Top periods (P:count): {:?}", locked, 100.0*locked as f64/121.0, &top[..top.len().min(10)]);
    // Print distinct transitions
    let mut prev_p = usize::MAX;
    for &(gg, pr, re, _mr, mz, _d) in res.iter() {
        if pr != prev_p && (pr > 0 || prev_p > 0) {
            if pr > 0 {
                println!("    纬={:4.2}掳 -> P={:3}  (r_end={:6.1}, maxZ={:5.1})", gg, pr, re, mz);
            }
            prev_p = pr;
        }
    }
}

fn main() {
    sweep_rule("90_90", 90.0, 90.0);
    sweep_rule("117_93", 117.0, 93.0);
    sweep_rule("73_125", 73.0, 125.0);
}
