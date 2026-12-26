use std::collections::HashMap;
use std::time::Instant;

/// CURVED-SPACE SPHERICAL ANT on S^2 (radius R_sph, Gaussian curvature K = 1/R^2)!
/// Uses exact SO(3) parallel transport:
///   State: unit position p on S^2, unit tangent heading t (p . t = 0).
///   Dot check: chordal distance ||R*p - R*d|| < dot_r (equivalently geodesic angle < 2*asin(dot_r/(2R))).
///   Blank: drop dot p, rotate t around normal p by +alpha.
///   Ink:   remove nearest dot, rotate t around normal p by -beta.
///   Step:  advance along great circle by angle ds = 1.0 / R_sph (exact parallel transport!).
///
/// Hypothesis (Gauss-Bonnet holonomy!):
///   Flat-space exact highways (90°,90°), (117°,93°), (73°,125°) bend on S^2 solely due to
///   intrinsic curvature K = 1/R^2, without changing (alpha, beta) by even 10^-16 deg!

#[derive(Clone, Copy)]
struct V3 { x: f64, y: f64, z: f64 }
impl V3 {
    #[inline(always)] fn dot(self, o: Self) -> f64 { self.x*o.x + self.y*o.y + self.z*o.z }
    #[inline(always)] fn cross(self, o: Self) -> Self {
        Self { x: self.y*o.z - self.z*o.y, y: self.z*o.x - self.x*o.z, z: self.x*o.y - self.y*o.x }
    }
    #[inline(always)] fn norm(self) -> Self {
        let l = (self.x*self.x + self.y*self.y + self.z*self.z).sqrt().max(1e-30);
        Self { x: self.x/l, y: self.y/l, z: self.z/l }
    }
    #[inline(always)] fn add(self, o: Self) -> Self { Self { x: self.x+o.x, y: self.y+o.y, z: self.z+o.z } }
    #[inline(always)] fn sub(self, o: Self) -> Self { Self { x: self.x-o.x, y: self.y-o.y, z: self.z-o.z } }
    #[inline(always)] fn scale(self, s: f64) -> Self { Self { x: self.x*s, y: self.y*s, z: self.z*s } }
}

fn run_sphere(label: &str, a_deg: f64, b_deg: f64, r_sph: f64, dot_r: f64, steps: usize) {
    let t0 = Instant::now();
    let ca = a_deg.to_radians().cos(); let sa = a_deg.to_radians().sin();
    let cb = b_deg.to_radians().cos(); let sb = (-b_deg).to_radians().sin();
    let ds = 1.0 / r_sph;
    let cds = ds.cos(); let sds = ds.sin();
    let r2 = dot_r * dot_r;
    let inv = 1.0 / dot_r;

    let mut p = V3 { x: 0.0, y: 0.0, z: 1.0 };
    let mut t = V3 { x: 1.0, y: 0.0, z: 0.0 };
    let mut bk: HashMap<(i32, i32, i32), Vec<V3>> = HashMap::with_capacity(8192);
    let mut dots = 0usize;
    let mut hits = 0usize;
    let mut max_geo = 0.0f64;
    let mut tail = Vec::with_capacity(5000);
    let tail_start = steps - 5000;

    // Also test exact return to north pole after moving away!
    let mut ref_p = V3 { x: 0.0, y: 0.0, z: 1.0 };
    let mut ref_t = V3 { x: 1.0, y: 0.0, z: 0.0 };
    let mut ref_d = 0usize;
    let mut found_p: Option<usize> = None;

    for i in 0..steps {
        let wp = p.scale(r_sph);
        let bx = (wp.x * inv).floor() as i32;
        let by = (wp.y * inv).floor() as i32;
        let bz = (wp.z * inv).floor() as i32;
        let mut bd2 = r2; let mut bc = (0, 0, 0); let mut bi = usize::MAX;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let ck = (bx + dx, by + dy, bz + dz);
                    if let Some(v) = bk.get(&ck) {
                        for (idx, d) in v.iter().enumerate() {
                            let d2 = (wp.x - d.x).powi(2) + (wp.y - d.y).powi(2) + (wp.z - d.z).powi(2);
                            if d2 < bd2 { bd2 = d2; bc = ck; bi = idx; }
                        }
                    }
                }
            }
        }
        let h: u8;
        let (yc, ys) = if bi != usize::MAX {
            bk.get_mut(&bc).unwrap().swap_remove(bi);
            dots -= 1; hits += 1; h = 1; (cb, sb)
        } else {
            bk.entry((bx, by, bz)).or_default().push(wp);
            dots += 1; h = 0; (ca, sa)
        };
        // Rotate tangent t around unit normal p: t' = t*cos + (p x t)*sin
        let side = p.cross(t);
        t = t.scale(yc).add(side.scale(ys));
        // Advance along great circle with exact parallel transport
        let np = p.scale(cds).add(t.scale(sds));
        let nt = t.scale(cds).sub(p.scale(sds));
        p = np; t = nt;
        if i & 127 == 127 {
            p = p.norm();
            t = t.sub(p.scale(t.dot(p))).norm();
        }
        let geo = p.z.clamp(-1.0, 1.0).acos() * r_sph;
        if geo > max_geo { max_geo = geo; }
        if i >= tail_start { tail.push(h); }

        if i == steps - 10_000 {
            ref_p = p; ref_t = t; ref_d = dots;
        } else if i > steps - 10_000 && found_p.is_none() {
            let dp = p.sub(ref_p);
            let dt = t.sub(ref_t);
            if dp.dot(dp).sqrt() * r_sph < 1e-4 && dt.dot(dt).sqrt() < 1e-4 && dots == ref_d {
                found_p = Some(i - (steps - 10_000));
            }
        }
    }
    let period = if let Some(fp) = found_p {
        format!("EXACT LOOP P={}", fp)
    } else {
        let mut pr = 0;
        for q in 2..=600 {
            if (0..2200).all(|j| tail[j] == tail[j + q]) { pr = q; break; }
        }
        if pr > 0 { format!("RIBBON P={}", pr) } else { "CHAOS/WRAP".into() }
    };
    let area = 4.0 * std::f64::consts::PI * r_sph * r_sph;
    println!(
        "  {:<8} R={:5.1} (A={:8.0}) | dots={:6} (ρ={:.2}) | maxGeo={:5.1}/{:5.1} | {:<18} ({:.2}s)",
        label, r_sph, area, dots, dots as f64 / area, max_geo, std::f64::consts::PI * r_sph, period, t0.elapsed().as_secs_f64()
    );
}

fn main() {
    println!("=========================================================================");
    println!("  DiscoveryLab :: CURVED-SPACE SPHERICAL ANT ON S^2 (Gauss-Bonnet Test)");
    println!("=========================================================================");
    for &(lbl, a, b) in &[("90_90", 90.0, 90.0), ("117_93", 117.0, 93.0), ("73_125", 73.0, 125.0)] {
        for &r_sph in &[10.0, 16.0, 25.0, 40.0, 70.0, 120.0] {
            run_sphere(lbl, a, b, r_sph, 0.45, 250_000);
        }
    }
}
