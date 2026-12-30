//! Round, holed and nested faces side by side, to closed forms worked out here.
use std::f64::consts::PI;

use geom_core::{Point2, RigidMotion, Tol, UnitVec3, Vec3, WorkAllowance};
use sweep::test_support::{corners, cylinder_of_arcs_at, finished, prism, revolved_about_y_at};
use topo::{AtRestBody, Body, ShellError};

use crate::layered::kind;

fn vol(body: &AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let e = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol)).unwrap().enclosure;
    (e.volume, e.volume_pad)
}

/// Says what a shell of `body` came to, against the skin `want`.
fn say(label: &str, body: &AtRestBody<f64>, t: f64, want: Option<f64>) {
    let from = std::time::Instant::now();
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        crate::common::shell_flat(body, t, &[], Tol::witness(), WorkAllowance::ONE)
    }));
    let took = from.elapsed().as_secs_f64();
    match out {
        Err(_) => println!("{label}: PANIC"),
        Ok(Err(e)) => println!("{label}: refused {} :: {} want {want:?} ({took:.1}s)", kind(&e), e),
        Ok(Ok(out)) => {
            let (got, pad) = vol(&out.body);
            let off = want.map(|w| got - w);
            let bad = off.is_some_and(|o| o.abs() > pad + 1e-7 * got.abs()) || want.is_none();
            println!("{label}: {} {got} pad {pad:.1e} off {off:?} ({took:.1}s)", if bad { "SERVED-WRONG" } else { "served" });
        }
    }
}

fn bool_(a: &AtRestBody<f64>, b: Body<f64>, add: bool) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let b = finished("tool", b, tol);
    let out = if add { topo::union(a, &b, tol) } else { topo::subtract(a, &b, tol) }.expect("builds");
    finished("part", Body::clone(&out.body().unwrap().body), tol)
}

fn disc(n: usize, r: f64, at: (f64, f64), z: f64, h: f64) -> Body<f64> {
    cylinder_of_arcs_at(n, r, Point2::new(at.0, at.1), z, h, Tol::witness())
}

/// A round part whose section is steps, its skin by the hollow's rings.
#[test]
fn nested() {
    let tol = Tol::witness();
    for h in [1.0, 0.99, 0.7, 1.2] {
        for t in [0.05, 0.2, 0.3] {
            // An annular groove from the top down to 1, and a bore from the
            // foot up to `h`, inside the groove's inner side: the foot's
            // ceiling is a disc inside the floor's own hole.
            let (a, b, c, r, top) = (1.0, 2.0, 3.0, 4.0, 3.0);
            let line = [(0.0, h), (a, h), (a, 0.0), (r, 0.0), (r, top), (c, top), (c, 1.0), (b, 1.0), (b, top), (0.0, top)];
            let body = finished("nest", revolved_about_y_at::<f64>(corners(&line), sweep::Revolution::Full, tol), tol);
            let part = r * r * top - a * a * h - (c * c - b * b) * (top - 1.0);
            let hollow = (r - t).powi(2) * (top - 2.0 * t) - (a + t).powi(2) * h - ((c + t).powi(2) - (b - t).powi(2)) * (top - 1.0);
            say(&format!("nested h{h} t{t}"), &body, t, Some(PI * (part - hollow)));
            // The same, the bore's ceiling below as an annulus round the
            // floor's disc.
            let line = [(0.0, 0.0), (a, 0.0), (b, 0.0), (b, h), (c, h), (c, 0.0), (r, 0.0), (r, top), (a, top), (a, 1.0), (0.0, 1.0)];
            let body = finished("nest2", revolved_about_y_at::<f64>(corners(&line), sweep::Revolution::Full, tol), tol);
            let part = r * r * top - a * a * (top - 1.0) - (c * c - b * b) * h;
            let hollow = (r - t).powi(2) * (top - 2.0 * t) - (a + t).powi(2) * (top - 1.0) - ((c + t).powi(2) - (b - t).powi(2)) * h;
            say(&format!("ring round disc h{h} t{t}"), &body, t, Some(PI * (part - hollow)));
        }
    }
}

/// A flanged cup whose foot and pocket are round and off centre, of `n` arcs,
/// scaled by `s` and turned.
#[test]
fn eccentric() {
    let tol = Tol::witness();
    for s in [1.0, 2e-6, 300.0] {
        for (gap, t) in [(0.5, 0.2), (0.41, 0.2), (0.4, 0.2), (0.39, 0.2), (0.1, 0.04), (0.01, 0.0045), (0.01, 0.0055)] {
            for h in [1.0, 0.97] {
                let label = format!("eccentric s{s} gap{gap} t{t} h{h}");
                let body = std::panic::catch_unwind(|| {
                    let top = finished("top", disc(2, 3.0 * s, (0.0, 0.0), h * s, (3.0 - h) * s), tol);
                    let body = bool_(&top, disc(3, 2.0 * s, (0.0, 0.0), 0.0, 1.5 * s), true);
                    // A pocket of radius 1, nearest the foot's edge by `gap`.
                    bool_(&body, disc(2, s, ((1.0 - gap) * s, 0.0), s, 4.0 * s), false)
                });
                let Ok(body) = body else { println!("{label}: unbuilt"); continue };
                let part = 4.0 * h + 9.0 * (3.0 - h) - 2.0;
                let hollow = (2.0 - t).powi(2) * h + (3.0 - t).powi(2) * (3.0 - 2.0 * t - h) - (1.0 + t).powi(2) * 2.0;
                let want = (gap > 2.0 * t).then_some(PI * (part - hollow) * s * s * s);
                say(&label, &body, t * s, want);
                if gap == 0.5 {
                    let turn = RigidMotion::rotation(UnitVec3::along(Vec3::new(1.0, 2.0, 3.0)), 0.7).unwrap();
                    let turned = finished("turned", topo::transform_rigid(&body, &turn).unwrap(), tol);
                    say(&format!("{label} turned"), &turned, t * s, want);
                }
            }
        }
    }
}

/// `n` by `n` blind square pockets in a plate, their floors level with the
/// foot of a flange, and as many slots in the foot: many near pairs.
#[test]
fn many_pairs() {
    let tol = Tol::witness();
    for n in [2usize, 4, 6, 8] {
        let side = n as f64 * 2.0 + 2.0;
        let mut body = finished("plate", prism(corners(&[(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)]), 2.0, tol), tol);
        for i in 0..n { for j in 0..n {
            let (x, y) = (1.5 + 2.0 * i as f64, 1.5 + 2.0 * j as f64);
            let tool = prism(corners(&[(x, y), (x + 1.0, y), (x + 1.0, y + 1.0), (x, y + 1.0)]), 5.0, tol);
            let up = topo::transform_rigid(&tool, &RigidMotion::translation(Vec3::new(0.0, 0.0, if (i + j) % 2 == 0 { 1.0 } else { -4.0 })).unwrap()).unwrap();
            body = bool_(&body, up, false);
        }}
        for t in [0.1, 0.24, 0.45] {
            let (tt, m) = (2.0 * t, (n * n) as f64);
            let part = side * side * 2.0 - m;
            let hollow = (side - tt).powi(2) * (2.0 - tt) - m * (1.0 + tt).powi(2);
            say(&format!("pockets {n}x{n} t{t}"), &body, t, Some(part - hollow));
        }
    }
}

/// The words of a refusal at a neck.
#[test]
fn words() {
    let tol = Tol::witness();
    for (by, h, t) in [(2.0, 0.7, 0.2), (1.9, 0.7, 0.2), (1.7, 1.0, 0.2), (1.7, 1.01, 0.2), (1.7, 0.9, 0.2), (2.2, 0.9, 0.2), (2.2, 0.7, 0.1), (2.2, 0.8, 0.1), (1.6, 0.9, 0.2), (1.6, 1.0, 0.2)] {
        let part = crate::slots::flanged_cup(by, h);
        let Ok(body) = std::panic::catch_unwind(|| part.body(tol)) else { println!("{by} {h}: unbuilt"); continue };
        let want = part.has_room(t).then(|| part.walls(t));
        say(&format!("cup by{by} h{h} t{t} room {}", part.has_room(t)), &body, t, want);
    }
}
