//! Ione, the storm caller: an anime picture made only by this code.
//!   ione SCALE OUT.png [x,y,w,h]      the page is 1200 x 1600 units
mod art;
mod body;
mod hair;
mod face;
#[allow(dead_code)]
mod paint;
mod scene;
use art::*;
use paint::*;

pub const W: f32 = 1200.0;
pub const H: f32 = 1600.0;
/// The gap in the clouds behind her, and the spark over her hand.
pub const SUN: P = (985.0, 330.0);
pub const SPARK: P = (322.0, 775.0);

fn main() {
    let v: Vec<String> = std::env::args().collect();
    let s: f32 = v.get(1).and_then(|v| v.parse().ok()).unwrap_or(1.0);
    let out = v.get(2).cloned().unwrap_or("ione.png".into());
    let cut: Option<[f32; 4]> = v.get(3).map(|v| { let q: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); [q[0], q[1], q[2], q[3]] });
    let mut a = Art::new(s, 0);
    scene::sky(&mut a);
    hair::back(&mut a);
    body::body(&mut a);
    face::face(&mut a);
    hair::front(&mut a);
    body::near_hand(&mut a);
    scene::spark(&mut a);
    scene::finish(&mut a.l);
    a.l.save(&out, cut);
}
