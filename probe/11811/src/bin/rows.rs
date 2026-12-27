//! The PR's rows under the mutants, and `reads` asked by hand.
#![allow(clippy::all)]
use probe11811::*;
use std::sync::atomic::Ordering::Relaxed;
use geom_brep::curve_face::WithEdge;
use geom_brep::curve_pair::{Flank, MeetingKind};
use topo::touch_arc::{self, probe11811::MUTANT, Course, Facing, TouchUnsaid};
use topo::{Body, FaceKey, EdgeKey};
#[path = "../shared.rs"]
mod shared;

fn passed(kinds: Vec<MeetingKind<f64>>, settled: bool, run: bool) -> WithEdge<f64> { WithEdge { kinds, settled, one_curve: run, shares_a_run: run } }
/// The edge of `f` whose carrier is a circle, the nearest to `q`.
fn edge_at(b: &Body<f64>, q: geom_core::Point3<f64>) -> EdgeKey {
    let mut all: Vec<_> = b.edges().map(|(k, e)| { let c = b.get_curve_geom(e.curve).unwrap().certified().unwrap(); (((c.carrier().eval(c.carrier().param_near(q, 0.5 * (c.params().0 + c.params().1)).unwrap()) - q).norm()), k) }).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0)); all[0].1
}

/// `a_listed_touch_is_asked_before_a_run`, its fixture drawn here.
fn listed_touch() {
    let f = frame(&mut Rng::new(7));
    let r = 0.4;
    for below in [false, true] {
        let small_c = if below { 1.0 - r } else { 1.0 + r };
        let arc_off = (2.0 * 0.9 * eps() / (1.0 / r + if below { -1.0 } else { 1.0 })).sqrt();
        let mid = std::f64::consts::FRAC_PI_2;
        let disc = |c: f64, r: f64, m: f64| lamina::<f64>(&f, on(((0.0, c), r, r), m - 1.2), &[arc((0.0, c), (r, r), true, (m - 1.2, m + 1.2), true, false)]).unwrap();
        let sides: [(Body<f64>, FaceKey); 2] = [disc(0.0, 1.0, mid), disc(small_c, r, if below { mid } else { -mid })];
        for x in [-arc_off, 0.0, arc_off] {
            let q = f.at(x, (1.0 - x * x).sqrt());
            let e = [0, 1].map(|i| edge_at(&sides[i].0, q));
            let c = [0, 1].map(|i| Course::of_edge(&sides[i].0, e[i], q, band()).unwrap());
            let touch_arc::About::Touch(parting) = touch_arc::about(&c[0], &c[1], band()) else { panic!("the two touch") };
            for kind in [MeetingKind::Touch { parting }, MeetingKind::Undecided] {
                let axis = topo::face_normal::face_outward_normal(&sides[0].0, sides[0].1).unwrap();
                let read = touch_arc::reads(&passed(vec![kind], true, true), [(&sides[0].0, sides[0].1, e[0]), (&sides[1].0, sides[1].1, e[1])], [&c[0], &c[1]], (axis.vec(), Facing::Same), band(),
                    || -> Result<bool, TouchUnsaid> { unreachable!("not the corners") });
                assert_eq!(read, Ok(below), "{kind:?} {x:e}");
            }
        }
    }
}

/// A run with an undecided meeting listed, on a spline met over its span and
/// on two copies of one line: whether the corners answer.
fn undecided_beside_a_run() {
    let f = frame(&mut Rng::new(9));
    let p = |x: f64, y: f64| f.at(x, y);
    let sq = || lamina::<f64>(&f, (0.0, 0.0), &[Seg::Line { to: (1.0, 0.0) }, Seg::Line { to: (1.0, 1.0) }, Seg::Line { to: (0.0, 1.0) }]).unwrap();
    let (a, b) = (sq(), sq());
    let n = geom::NurbsCurve3::interpolate(&[p(0.0, 0.0), p(1.0, 1.5), p(2.0, 0.2), p(1.4, -1.0), p(0.6, -0.4), p(0.2, 1.8)], 3);
    let spline = geom::Curve3::Nurbs(std::sync::Arc::new(n.expect("a cubic")));
    let e = [&a, &b].map(|s| edge_at(&s.0, p(0.5, 0.0)));
    let line = |s: &Lam<f64>, e| Course::of_edge(&s.0, e, p(0.5, 0.0), band()).unwrap();
    let on = |span: (f64, f64), at| Course { curve: spline.clone(), span, at, stops: true };
    let axis = topo::face_normal::face_outward_normal(&a.0, a.1).unwrap().vec();
    for (what, c) in [("a line's two copies", [line(&a, e[0]), line(&b, e[1])]), ("one spline's two spans", [on((0.0, 0.7), 0.5), on((0.3, 1.0), 0.5)])] {
        for m in [0, 1] {
            MUTANT.store(m, Relaxed);
            let read = touch_arc::reads(&passed(vec![MeetingKind::Undecided], false, true), [(&a.0, a.1, e[0]), (&b.0, b.1, e[1])], [&c[0], &c[1]], (axis, Facing::Same), band(),
                || -> Result<bool, TouchUnsaid> { println!("    the corners are asked"); Ok(false) });
            println!("  {what}, an undecided meeting listed beside the run, m{m}: {read:?}");
        }
    }
    let _ = Flank::Left;
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let rows: [(&str, fn()); 5] = [("a_listed_touch_is_asked_before_a_run (ported)", listed_touch),
        ("a_bar_trimmed_twice", shared::a_bar_trimmed_twice_holds_turned_what_it_holds_upright), ("a_strip_past_the_band", shared::a_strip_past_the_band_is_never_no_area),
        ("a_plug", shared::a_plug_shares_nothing_with_its_ring), ("a_run_of_a_boxed_length", shared::a_run_of_a_boxed_length_answers_as_its_members)];
    for (name, row) in rows { for m in 0..=6u8 {
        MUTANT.store(m, Relaxed);
        let r = std::panic::catch_unwind(row);
        println!("m{m} {name}: {}", match r { Ok(()) => "green".into(), Err(e) => format!("RED {}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default().chars().take(140).collect::<String>().replace('\n', " ")) });
    } }
    MUTANT.store(0, Relaxed);
    let _ = std::panic::take_hook();
    undecided_beside_a_run();
}
