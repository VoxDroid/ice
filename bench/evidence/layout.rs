//! Evidence for decision D7: how much does memory layout alone change a loop?
//! Same work, same compiler, same flags. Only the layout differs.
//! Run: rustc -C opt-level=3 -C target-cpu=native bench/evidence/layout.rs -o target/layout && target/layout
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Copy)]
#[allow(dead_code)]
struct Particle {
    x: f32,
    y: f32,
    z: f32,
    mass: f32,
    id: u64,
    flags: u32,
}

#[inline(never)]
fn rows(particles: &mut [Particle], dx: f32) {
    for p in particles {
        p.x += dx;
    }
}

#[inline(never)]
fn columns(xs: &mut [f32], dx: f32) {
    for x in xs {
        *x += dx;
    }
}

/// Median nanoseconds per element over 31 samples.
fn sample(count: usize, mut work: impl FnMut()) -> f64 {
    let repeats = (20_000_000 / count).max(1);
    let mut times: Vec<f64> = (0..31)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..repeats {
                work();
            }
            start.elapsed().as_nanos() as f64 / (repeats * count) as f64
        })
        .collect();
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

fn main() {
    println!("size_of::<Particle>() = {} bytes", size_of::<Particle>());
    println!("elements, rows ns/elem, columns ns/elem, ratio");
    for count in [1_000, 10_000, 100_000, 1_000_000, 10_000_000] {
        let one = Particle { x: 1.0, y: 0.0, z: 0.0, mass: 1.0, id: 0, flags: 0 };
        let mut aos = vec![one; count];
        let mut soa = vec![1.0f32; count];
        let a = sample(count, || rows(black_box(&mut aos), black_box(0.5)));
        let b = sample(count, || columns(black_box(&mut soa), black_box(0.5)));
        println!("{count}, {a:.4}, {b:.4}, {:.1}x", a / b);
    }
}
