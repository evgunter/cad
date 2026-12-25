//! [`super::closest_pair`]'s tangents against central differences of its own
//! `f64` answer at two steps, in each of its four cases.

use geom_core::test_support::RawEnds as _;
use geom_core::{Dual, Interval, Real, TangentSlot};

use super::digest_rows::{Drawn, Rng, built, draw};
use crate::curve_pair::Span;

/// A drawn pose: the curves, where each run ends and at what rate it moves.
#[derive(Clone, Copy, Debug)]
struct Posed {
    a: Drawn,
    b: Drawn,
    off: [f64; 3],
    rate: [f64; 3],
    ends: [[f64; 2]; 2],
    end_rates: [[f64; 2]; 2],
    held: [bool; 2],
}

/// The pair at the parameter `p`, from the middles.
fn pair<T: geom::StoresFoot>(w: &Posed, p: T) -> (T, T) {
    searched(w, p, 12)
}

/// The pair after `runs` searches, each from the last.
fn searched<T: geom::StoresFoot>(w: &Posed, p: T, runs: usize) -> (T, T) {
    let c = T::from_f64;
    let by = core::array::from_fn(|k| c(w.off[k]) + p * c(w.rate[k]));
    let a = built(w.a, by);
    let b = built(w.b, [c(0.0); 3]);
    let end = |i: usize| {
        let at = |k: usize| c(w.ends[i][k]) + p * c(w.end_rates[i][k]);
        (at(0), at(1))
    };
    let mid = |i: usize| c(0.5 * (w.ends[i][0] + w.ends[i][1]));
    let (sa, sb) = (Span::new(&a, end(0)), Span::new(&b, end(1)));
    let hold = |i: usize| w.held[i].then(|| end(i));
    // Many searches, each from the last: at the root, not near it.
    let mut at = (mid(0), mid(1));
    for _ in 0..runs {
        at = super::closest_pair((&sa, &sb), at, |_| true, (hold(0), hold(1)));
    }
    at
}

fn posed(rng: &mut Rng, i: usize) -> Posed {
    let kinds = [(0, 0), (0, 1), (2, 0), (1, 2), (0, 3), (3, 1), (3, 3)][i % 7];
    let (a, b) = (draw(rng, kinds.0), draw(rng, kinds.1));
    let mid = |k: usize| if k < 3 { 0.0 } else { 0.5 };
    // Which side is held off its root by its run's lower end.
    let case = i / 7 % 4;
    let ends = |k: usize, out: bool| {
        if out {
            [mid(k) + 0.12, mid(k) + 0.42]
        } else {
            [mid(k) - 0.4, mid(k) + 0.45]
        }
    };
    let off = [0.02, 0.01, -0.02].map(|x: f64| x * rng.r(-1.0, 1.0));
    Posed {
        a,
        b,
        off,
        rate: [rng.r(-1.0, 1.0), rng.r(-1.0, 1.0), rng.r(-1.0, 1.0)],
        ends: [ends(kinds.0, case & 1 == 1), ends(kinds.1, case & 2 == 2)],
        end_rates: [[1.7, -0.6], [-0.9, 0.4]],
        held: [true, true],
    }
}

#[test]
fn a_closest_pairs_tangents_are_the_differences_of_its_values() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    // Per case: judged, worst error at each dual, not real.
    let mut told = [(0usize, 0.0f64, 0.0f64, 0usize); 4];
    let mut off = Vec::new();
    for i in 0..84 {
        let w = posed(&mut rng, i);
        let got = pair::<f64>(&w, 0.0);
        // Only a pair that solves its equations is judged: the search can end
        // on an orbit about a pair far apart beside its curves' radii.
        let (ca, cb) = (built(w.a, w.off), built(w.b, [0.0; 3]));
        let ((pa, da), (pb, db)) = (ca.ders1(got.0), cb.ders1(got.1));
        let level = [(pb - pa).dot(da), (pb - pa).dot(db)];
        let on = |x: f64, k: usize| w.ends[k].contains(&x);
        if (!on(got.0, 0) && level[0].abs() > 1e-13) || (!on(got.1, 1) && level[1].abs() > 1e-13) {
            continue;
        }
        let case = usize::from(on(got.0, 0)) + 2 * usize::from(on(got.1, 1));
        let slope = |h: f64| {
            let (u, v) = (pair::<f64>(&w, h), pair::<f64>(&w, -h));
            [(u.0 - v.0) / (2.0 * h), (u.1 - v.1) / (2.0 * h)]
        };
        let (d1, d2) = (slope(1e-5), slope(4e-6));
        // Only a pair whose difference is a slope: the two steps agree.
        if (0..2).any(|k| (d1[k] - d2[k]).abs() > 1e-5 * (1.0 + d1[k].abs()))
            || d1[0].abs().max(d1[1].abs()) > 1e3
        {
            continue;
        }
        let f = pair(&w, Dual::<f64>::new(0.0, 1.0));
        let g = pair(
            &w,
            Dual::<Interval>::new(Interval::from_f64(0.0), Interval::from_f64(1.0)),
        );
        let slot = |t: Dual<Interval>| {
            let d = t.slot(TangentSlot(0)).unwrap();
            (d.lo(), d.hi())
        };
        let told = &mut told[case];
        told.0 += 1;
        for (k, (f, g)) in [(f.0, g.0), (f.1, g.1)].into_iter().enumerate() {
            let scale = 1.0 + d1[k].abs();
            let ef = (f.deriv - d1[k]).abs() / scale;
            let (lo, hi) = slot(g);
            let eg = (lo - d1[k]).max(d1[k] - hi).max(0.0) / scale;
            let eg = eg.max((0.5 * (lo + hi) - d1[k]).abs() / scale);
            if !(ef.is_finite() && eg.is_finite()) {
                told.3 += 1;
                continue;
            }
            told.1 = told.1.max(ef);
            told.2 = told.2.max(eg);
            if ef.max(eg) > 1e-4 {
                off.push(format!("{i} case {case} side {k}: f64 {} interval [{lo}, {hi}] differences {} {}; at {got:?}", f.deriv, d1[k], d2[k]));
            }
        }
    }
    println!(
        "CASES free, a held, b held, both: (judged, worst Dual<f64>, worst Dual<Interval>, not real) {told:?}"
    );
    println!("OFF {}", off.len());
    for line in off.iter().take(12) {
        println!("{line}");
    }
    assert!(told.iter().all(|t| t.0 > 10), "{told:?}");
    assert!(off.is_empty());
}

fn two_lines<T: geom::StoresFoot>(slide: T, d: [f64; 3]) -> (geom::Curve3<T>, geom::Curve3<T>) {
    let c = T::from_f64;
    let line = |o: T, d: [f64; 3]| {
        geom::Curve3::Line(geom::Line {
            origin: geom_core::Point3::new(o, c(0.0), c(0.0)),
            dir: geom_core::UnitVec3::squared(geom_core::Vec3::new(c(d[0]), c(d[1]), c(d[2]))),
        })
    };
    (line(c(0.0), [1.0, 0.0, 0.0]), line(slide, d))
}

/// The edges of "held", printed: a free root on its run's end, a run whose
/// two ends are one value, a wide end, and parallel lines.
#[test]
fn the_edges_of_held() {
    type D = Dual<f64>;
    type I = Dual<Interval>;
    let i = Interval::from_f64;
    let up = [0.0, 1.0, 0.0];
    // The second line crosses the first at x = 0.25 + p.
    let (a, b) = two_lines(D::new(0.25, 1.0), up);
    let run = |lo: D, hi: D| {
        let (sa, sb) = (
            Span::new(&a, (lo, hi)),
            Span::new(&b, (D::from_f64(-1.0), D::from_f64(1.0))),
        );
        super::closest_pair(
            (&sa, &sb),
            (D::from_f64(0.3), D::from_f64(0.1)),
            |_| true,
            (Some((lo, hi)), None),
        )
        .0
    };
    println!(
        "EDGE root on a still end, root's rate 1: {:?}",
        run(D::from_f64(0.25), D::from_f64(1.0))
    );
    println!(
        "EDGE one-value run at 0.1, rates (2, 5), root above: {:?}",
        run(D::new(0.1, 2.0), D::new(0.1, 5.0))
    );
    println!(
        "EDGE run back, ends (1, 0.5 rate 3): {:?}",
        run(D::from_f64(1.0), D::new(0.5, 3.0))
    );

    let (a, b) = two_lines(I::new(i(0.25), i(1.0)), up);
    let run = |lo: I, hi: I| {
        let (sa, sb) = (
            Span::new(&a, (lo, hi)),
            Span::new(&b, (I::from_f64(-1.0), I::from_f64(1.0))),
        );
        super::closest_pair(
            (&sa, &sb),
            (I::from_f64(0.45), I::from_f64(0.1)),
            |_| true,
            (Some((lo, hi)), None),
        )
        .0
    };
    let wide = |lo: f64, hi: f64, d: f64| I::new(Interval::from_bounds(lo, hi), i(d));
    println!(
        "EDGE wide end [0.4, 0.401] rate 3: {:?}",
        run(wide(0.4, 0.401, 3.0), I::from_f64(1.0))
    );
    println!(
        "EDGE wide end holds the root, [0.2499, 0.2501] rate 3: {:?}",
        run(wide(0.2499, 0.2501, 3.0), I::from_f64(1.0))
    );
    println!(
        "EDGE ends overlap, [0.4,0.6] rate 3 and [0.5,0.7] rate 7: {:?}",
        run(wide(0.4, 0.6, 3.0), wide(0.5, 0.7, 7.0))
    );

    let (a, b) = two_lines(D::new(0.25, 1.0), [1.0, 0.0, 0.0]);
    let free = (
        Span::new(&a, (D::from_f64(0.0), D::from_f64(1.0))),
        Span::new(&b, (D::from_f64(0.0), D::from_f64(1.0))),
    );
    println!(
        "EDGE parallel, free: {:?}",
        super::closest_pair(
            (&free.0, &free.1),
            (D::from_f64(0.5), D::from_f64(0.5)),
            |_| true,
            (None, None)
        )
    );
    let (a, b) = two_lines(I::new(i(0.25), i(1.0)), [1.0, 0.0, 0.0]);
    let free = (
        Span::new(&a, (I::from_f64(0.0), I::from_f64(1.0))),
        Span::new(&b, (I::from_f64(0.0), I::from_f64(1.0))),
    );
    println!(
        "EDGE parallel, free, interval: {:?}",
        super::closest_pair(
            (&free.0, &free.1),
            (I::from_f64(0.5), I::from_f64(0.5)),
            |_| true,
            (None, None)
        )
    );
}

/// What the trim side's door makes of a searched pair whose tangent is not
/// real, printed: the door's own equation is regular here, at a right angle.
#[test]
fn a_searched_pairs_tangent_at_the_storing_door() {
    use crate::curve_face::{TrimMember as Member, stored_beside};
    let up = [0.0, 1.0, 0.0];
    let (a, b) = two_lines(Dual::<f64>::new(0.25, 1.0), up);
    let c = Dual::<f64>::from_f64;
    let (sa, sb) = (
        Span::new(&a, (c(0.0), c(1.0))),
        Span::new(&b, (c(-1.0), c(1.0))),
    );
    for (label, d) in [("still", 0.0), ("any number", 7.0), ("not real", f64::NAN)] {
        let (t, u) = (Dual::new(0.25, d), Dual::new(0.0, d));
        println!(
            "DOOR {label}: {:?}",
            stored_beside(t, &sa, Member::Edge(&sb, u))
        );
    }
}
