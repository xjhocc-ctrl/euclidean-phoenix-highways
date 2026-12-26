use std::collections::HashMap;
use std::time::Instant;

#[derive(Clone, Copy)]
struct Dot { x: f64, y: f64 }

fn run_long(label: &str, a_deg: f64, b_deg: f64, dot_r: f64, steps: usize) {
    let t0 = Instant::now();
    let alpha = a_deg.to_radians();
    let beta = b_deg.to_radians();
    let r2 = dot_r * dot_r;
    let inv = 1.0 / dot_r;
    let mut x = 0.0f64; let mut y = 0.0f64; let mut th = 0.0f64;
    let mut bk: HashMap<(i32, i32), Vec<Dot>> = HashMap::with_capacity(1_000_000);
    let mut dots = 0usize;
    let mut max_r = 0.0f64;
    let step_report = steps / 10;
    println!("\n=== {} :: ({}°, {}°) r={} ({}M steps) ===", label, a_deg, b_deg, dot_r, steps / 1_000_000);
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
        if bi != usize::MAX {
            bk.get_mut(&bc).unwrap().swap_remove(bi);
            dots -= 1; th -= beta;
        } else {
            bk.entry((bx, by)).or_default().push(Dot { x, y });
            dots += 1; th += alpha;
        }
        x += th.cos(); y += th.sin();
        let r = (x * x + y * y).sqrt();
        if r > max_r { max_r = r; }
        if i % step_report == 0 {
            println!("  {:3}M: r={:7.1} | maxR={:7.1} | active_dots={:8} | elapsed={:.1}s",
                i / 1_000_000, r, max_r, dots, t0.elapsed().as_secs_f64());
        }
    }
}

fn main() {
    run_long("CATHEDRAL RING", 106.0, 15.0, 0.45, 50_000_000);
    run_long("DEFECTIVE LANGTON", 90.05, 90.05, 0.45, 50_000_000);
}
