use std::collections::HashMap;

#[derive(Clone, Copy)]
struct Dot { x: f64, y: f64 }

fn main() {
    let a_deg = 117.05f64;
    let b_deg = 93.05f64;
    let dot_r = 0.45f64;
    let alpha = a_deg.to_radians();
    let beta = b_deg.to_radians();
    let r2 = dot_r * dot_r;
    let inv = 1.0 / dot_r;
    let mut x = 0.0f64; let mut y = 0.0f64; let mut th = 0.0f64;
    let mut bk: HashMap<(i32, i32), Vec<Dot>> = HashMap::with_capacity(200_000);
    let mut dots = 0usize;

    let mut ref_pose = (0.0, 0.0, 0.0, 0usize);
    let mut ref_hits = Vec::new();
    let mut hits_tail = Vec::new();

    let total = 2_010_000usize;
    for i in 1..=total {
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

        if i == 2_000_000 {
            ref_pose = (x, y, th, dots);
            println!("At 2,000,000: pos=({:.4}, {:.4}) r={:.4} dots={}", x, y, x.hypot(y), dots);
        }
        if i > 2_000_000 {
            hits_tail.push(h);
            let d = (x - ref_pose.0).hypot(y - ref_pose.1);
            let dth = ((th - ref_pose.2).to_degrees()).rem_euclid(360.0);
            let dth_err = dth.min(360.0 - dth);
            if d < 1e-4 && dth_err < 1e-3 && dots == ref_pose.3 {
                println!("*** EXACT RETURN TO 2M STATE AT STEP {} (SUPER-PERIOD T = {} steps!!) | err_pos={:.2e} | err_deg={:.2e} ***",
                    i, i - 2_000_000, d, dth_err);
                break;
            }
        }
        if i >= 1_995_000 && i <= 2_000_000 {
            ref_hits.push(h);
        }
        if i == total {
            // Check small period inside ref_hits directly!
            let mut found = None;
            for p in 1..2500 {
                let mut ok = true;
                for j in 0..2000 {
                    if ref_hits[j] != ref_hits[j + p] { ok = false; break; }
                }
                if ok { found = Some(p); break; }
            }
            println!("No return within 10k; period in [1.995M..2.000M] = {:?}", found);
            // Also sample r every 500 steps near 2M
            let min_r_off = hits_tail.len();
            let _ = min_r_off;
        }
    }
}
