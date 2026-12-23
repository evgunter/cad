//! Heads on a sphere, a torus and a cone beside the search by halving.
#![allow(warnings, clippy::all, clippy::pedantic)]
use super::*;
use crate::clearance::second_probe as p;

#[test]
fn second_patches() {
    let mut rng = test_utils::fuzz::start("patches2");
    let count: usize = std::env::var("HBG_N").ok().and_then(|v| v.parse().ok()).unwrap_or(150) / 5;
    let polar = Patch { v: (0.5, FRAC_PI_2), ..SPHERE };
    let fan = Patch { v: (0.0, 1.5), u: (-1.4, 1.4), ..CONE };
    let mut bad = 0;
    let _ = 0; for (what, patch) in [("sphere", SPHERE), ("polar", polar), ("torus", TORUS), ("cone", CONE), ("fan", fan)] {
        if std::env::var("HBG_FACE").is_ok_and(|w| w != what) { continue; }
        let patch = posed(patch, Pose::turned());
        let (body, [face, _]) = patch.body::<f64>();
        let (mut names, mut edges) = (vec![], vec![]);
        for _ in 0..count {
            let pick = |rng: &mut test_utils::fuzz::Rng, (a, b): (f64, f64)| match rng.below(4) { 0 => a, 1 => b, _ => rng.range(a, b) };
            let (u, v) = (pick(&mut rng, patch.u), pick(&mut rng, patch.v));
            let (q, [du, dv, n]) = patch.jet(u, v);
            let az = rng.range(-3.2, 3.2);
            let n = if rng.below(2) == 0 { n } else { -n };
            let (s, len) = (rng.log_uniform(1e-6, 1.0), rng.log_uniform(1e-6, 0.3));
            let (nm, ed) = p::random_edge(&mut rng, q, du * az.cos() + dv * az.sin(), n, s, len);
            names.push(format!("u {u:.3} v {v:.3} az {az:.2} {nm}"));
            edges.push(ed);
        }
        let got = p::both(&body, face, &edges, false);
        bad += p::judge(what, &names, &edges, &got, None);
    }
    assert_eq!(bad, 0);
}
