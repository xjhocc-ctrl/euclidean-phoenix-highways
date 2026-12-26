use std::collections::HashMap;
use std::time::Instant;

#[derive(Clone, Copy)]
struct Dot { x: f64, y: f64 }

fn run_detuned(a_deg: f64, b_deg: f64, dot_r: f64, steps: usize) {
    let t0 = Instant::now();
    let alpha = a_deg.to_radians();
    let beta = b_deg.to_radians();
    let r2 = dot_r * dot_r;
    let inv = 1.0 / dot_r;
    let mut x = 0.0f64; let mut y = 0.0f64; let mut th = 0.0f64;
    let mut bk: HashMap<(i32, i32), Vec<Dot>> = HashMap::with_capacity(65536);
    let mut dots = 0usize;
    let mut max_r = 0.0f64;
    let mut snapshots = Vec::new();
    let mut hits_tail = Vec::new();
    let mut ref_pose = (0.0, 0.0, 0.0, 0usize);
    let mut found_p: Option<usize> = None;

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
            dots -= 1; th -= beta; h = 1;
        } else {
            bk.entry((bx, by)).or_default().push(Dot { x, y });
            dots += 1; th += alpha; h = 0;
        }
        x += th.cos(); y += th.sin();
        let r = (x * x + y * y).sqrt();
        if r > max_r { max_r = r; }
        if i % (steps / 5) == 0 {
            snapshots.push(format!("{}k:r={:.0},d={}", i / 1000, r, dots));
        }
        if i == steps - 2000 {
            ref_pose = (x, y, th, dots);
        } else if i > steps - 2000 && found_p.is_none() {
            hits_tail.push(h);
            let d = (x - ref_pose.0).hypot(y - ref_pose.1);
            let dt = ((th - ref_pose.2).to_degrees()).rem_euclid(360.0);
            if d < 1e-4 && dt.min(360.0 - dt) < 1e-3 && dots == ref_pose.3 {
                found_p = Some(i - (steps - 2000));
            }
        }
    }
    let fate = match found_p {
        Some(p) => format!("CLOSED LOOP P={}", p),
        None => "STILL ALIVE".into(),
    };
    println!(
        "({:6.2}°, {:6.2}°) | maxR={:7.1} | final_dots={:7} | {:<18} | {} ({:.2}s)",
        a_deg, b_deg, max_r, dots, fate, snapshots.join(" "), t0.elapsed().as_secs_f64()
    );
}

fn main() {
    println!("=== DEFECTIVE LANGTON & DETUNED EUCLIDEAN HIGHWAY FATES (dot_r=0.45, 5M steps) ===");
    for &(a, b) in &[
        (90.05, 90.05),
        (90.10, 90.10),
        (90.20, 90.20),
        (90.05, 89.95),
        (90.10, 89.90),
        (117.05, 93.05),
        (117.02, 93.02),
        (117.00, 93.05),
        (73.05, 125.05),
        (73.00, 125.10),
        (81.05, 70.00),
    ] {
        run_detuned(a, b, 0.45, 5_000_000);
    }
}
