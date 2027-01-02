//! **A circle or an ellipse against a spheroid** (`curve_face::cross`, a
//! rim against a spheroid's face): its crossings, against the sign changes
//! of the spheroid's own form along it, and the classes of one that touches,
//! misses or lies on it, at ratios from a hundredth to a hundred.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use core::f64::consts::TAU;
use geom::{Curve3, Frame, SpheroidRadii, Surface};
use geom_brep::ScalarLanes;
use geom_brep::curve_face::{MeetingKind, Pose, cross};
use geom_brep::curve_pair::Span;
use geom_core::lift::Stated;
use geom_core::test_support::RawEnds;
use geom_core::{Interval, Point3, Size, Tol, Vec3};

const RADII: [(f64, f64); 6] = [
    (1.0, 1.5),
    (1.5, 1.0),
    (1.0, 100.0),
    (100.0, 1.0),
    (0.01, 1.0),
    (1.0, 0.01),
];

fn frame() -> Frame<f64> {
    Frame::new(
        Point3::new(0.4, -1.1, 0.7),
        Vec3::new(2.0, -1.0, 2.0) / 3.0,
        Vec3::new(1.0, 2.0, 0.0) / 5.0_f64.sqrt(),
    )
}

fn spheroid((a, c): (f64, f64)) -> Surface<f64> {
    Surface::Spheroid {
        frame: frame(),
        radii: SpheroidRadii::fixture(a, c, Tol::witness()),
    }
}

/// `(x² + y²)/a² + z²/c² − 1` in the spheroid's own axes.
fn form((a, c): (f64, f64), p: Point3<f64>) -> f64 {
    let d = p - frame().origin();
    let (x, y, z) = (
        d.dot(frame().u_ref()),
        d.dot(frame().v_ref()),
        d.dot(frame().axis()),
    );
    (x * x + y * y) / (a * a) + z * z / (c * c) - 1.0
}

fn conic(centre: Point3<f64>, (n, u): (Vec3<f64>, Vec3<f64>), (p, q): (f64, f64)) -> Curve3<f64> {
    if p == q {
        Curve3::circle(centre, n, Size::fixture(p), u)
    } else {
        Curve3::ellipse(centre, n, Size::fixture(p), Size::fixture(q), u).unwrap()
    }
}

/// What `cross` read of the whole turn: the pose's class, or each
/// crossing's parameter, as its box's two ends, or a refusal.
#[derive(Debug, PartialEq)]
enum Read {
    On,
    Touch,
    At(Vec<(f64, f64)>),
    Refused,
}

fn read<T: ScalarLanes>(carrier: &Curve3<f64>, s: &Surface<f64>) -> Read
where
    T::Value: RawEnds,
{
    let at = |x: f64| T::from_f64(x);
    let (carrier, surface) = (carrier.fixture_at(Stated(&at)), s.fixture_at(Stated(&at)));
    let span = Span::new(&carrier, (at(0.1), at(0.1 + TAU)));
    let Ok(found) = cross(&span, &surface, band()) else {
        return Read::Refused;
    };
    match found.pose {
        Pose::Lies(_) => Read::On,
        Pose::Tangent(_) => Read::Touch,
        _ => Read::At(
            found
                .meetings
                .iter()
                .map(|m| {
                    assert!(matches!(m.kind, MeetingKind::Cross), "{m:?}");
                    let t = m.place.value();
                    (t.lo(), t.hi())
                })
                .collect(),
        ),
    }
}

const STEPS: u32 = 20_000;

/// Where the form changes sign along a turn of `curve`, each to a step.
fn changes(radii: (f64, f64), curve: &Curve3<f64>) -> Vec<f64> {
    let t = |i: u32| 0.1 + TAU * f64::from(i) / f64::from(STEPS);
    let outside = |i: u32| form(radii, curve.eval(t(i))) > 0.0;
    (0..STEPS)
        .filter(|&i| outside(i) != outside(i + 1))
        .map(t)
        .collect()
}

/// Conics about the spheroid at every scale of it, none of them within a
/// hundredth of its size of a touch: their crossings are the sign changes of
/// the form, each at one, and at both scalars.
///
/// Mutant: the walk's offset not mapped, which reads the distance from the
/// inscribed sphere.
#[test]
fn a_conics_crossings_are_the_sign_changes_of_the_form() {
    let mut met = [0_usize; 5];
    let fine = band().zero() < 1e-10;
    for (a, c) in RADII {
        // The form's rounding is charged over its floor, the ratio, and at
        // the finest tolerance is past the band at a far one.
        if fine && f64::max(a / c, c / a) > 10.0 {
            continue;
        }
        let s = spheroid((a, c));
        let f = frame();
        let at = |x: f64, y: f64, z: f64| {
            f.origin() + (f.u_ref() * x + f.v_ref() * y) * a + f.axis() * (z * c)
        };
        let (n0, n1) = (
            Vec3::new(0.3, 0.5, 0.8).normalize(),
            Vec3::new(-0.7, 0.2, 0.4).normalize(),
        );
        let small = a.min(c);
        for (centre, n, r) in [
            (at(0.8, 0.5, 0.1), n0, (0.7 * small, 0.7 * small)),
            (at(0.6, 0.1, 0.7), n1, (0.9 * small, 0.4 * small)),
            (at(0.0, 0.1, 0.0), n0, (3.0 * a.max(c), 0.6 * small)),
            (at(0.0, 0.0, 0.0), f.axis(), (1.3 * a, 0.6 * a)),
            (at(0.0, 0.0, 0.1), f.u_ref(), (1.4 * a.max(c), 0.4 * small)),
            (at(3.0, 0.0, 0.0), n1, (0.8 * small, 0.5 * small)),
            (at(0.1, 0.0, 0.1), n1, (0.3 * small, 0.3 * small)),
        ] {
            let u = n.cross(Vec3::new(0.1, 0.9, -0.4)).normalize();
            let curve = conic(centre, (n, u), r);
            let changes = changes((a, c), &curve);
            met[changes.len()] += 1;
            let case = format!("({a}, {c}), {curve:?}");
            let held = |got: Read| {
                let Read::At(found) = got else {
                    panic!("{case}: {got:?} against {changes:?}");
                };
                assert_eq!(found.len(), changes.len(), "{case}: {found:?}, {changes:?}");
                for (&(lo, hi), want) in found.iter().zip(&changes) {
                    let step = TAU / f64::from(STEPS);
                    assert!(
                        lo <= want + step && hi >= *want,
                        "{case}: {found:?}, {changes:?}"
                    );
                }
            };
            held(read::<f64>(&curve, &s));
            held(read::<Interval>(&curve, &s));
        }
    }
    assert!(fine || met[0] >= 6 && met[2] >= 6 && met[4] >= 2, "{met:?}");
}

/// **A span that ends where its conic crosses the spheroid meets it at those
/// ends and nowhere else**: each part of a conic from one of its crossings to
/// the next, inside the body or outside it.
#[test]
fn a_span_that_ends_on_the_wall_meets_it_at_its_ends() {
    let fine = band().zero() < 1e-10;
    for (a, c) in RADII {
        if fine && f64::max(a / c, c / a) > 10.0 {
            continue;
        }
        let s = spheroid((a, c));
        let f = frame();
        let centre = f.origin() + (f.u_ref() * 0.8 + f.v_ref() * 0.5) * a + f.axis() * (0.1 * c);
        let n = Vec3::new(0.3, 0.5, 0.8).normalize();
        let u = n.cross(Vec3::new(0.1, 0.9, -0.4)).normalize();
        let small = a.min(c);
        for r in [(0.7 * small, 0.7 * small), (0.8 * small, 0.5 * small)] {
            let curve = conic(centre, (n, u), r);
            let case = format!("({a}, {c}), {r:?}");
            let Read::At(whole) = read::<f64>(&curve, &s) else {
                panic!("{case}: no crossing");
            };
            assert!(whole.len() >= 2, "{case}: {whole:?}");
            for (k, &(lo, _)) in whole.iter().enumerate() {
                let hi = whole.get(k + 1).map_or(whole[0].0 + TAU, |next| next.0);
                let found = cross(&Span::new(&curve, (lo, hi)), &s, band())
                    .unwrap_or_else(|e| panic!("{case}: {e:?}"));
                let at: Vec<f64> = found.meetings.iter().map(|m| m.place.value()).collect();
                let near = |x: f64, y: f64| (x - y).abs() * small < 10.0 * band().zero();
                assert!(
                    at.len() == 2 && near(at[0], lo) && near(at[1], hi),
                    "{case}: {at:?} on ({lo}, {hi})"
                );
            }
        }
    }
}

/// **A circle in a tangent plane touches where it passes the point**: moved
/// out past `Kε` it clears, moved in past it crosses, and within `ε`
/// it is read to touch or is refused, and never read on it, clear or crossing.
/// Between them it is refused or read clear. Every touch here is refused: the
/// circle's image is an ellipse, whose double root is not told from two near
/// ones. At a pole it is a circle, and
/// [`a_conic_off_the_wall_is_not_read_on_it_by_its_image`] reads the touch.
///
/// Mutant: the circle's clearance read from its offset on the body and not on
/// the image.
#[test]
fn a_circle_touches_a_spheroid_only_within_the_band() {
    let (zero, k) = (band().zero(), band().escalate());
    let mut crossed = 0;
    for (a, c) in RADII {
        let s = spheroid((a, c));
        let r = 0.3 * a.min(c);
        for (u, v) in [(0.7, 0.4), (2.9, -1.1), (4.0, 1.5), (0.0, 0.0)] {
            let (p, n) = (s.eval(u, v), s.normal(u, v));
            let east = frame().axis().cross(n).normalize();
            let north = n.cross(east);
            for heading in [0.0_f64, 0.9] {
                let way = east * heading.cos() + north * heading.sin();
                let at = |off: f64| {
                    let curve = conic(p + way * r + n * off, (n, way), (r, r));
                    (
                        read::<f64>(&curve, &s),
                        format!("({a}, {c}), ({u}, {v}), {off:e}"),
                    )
                };
                for off in [0.0, 0.8 * zero, -0.8 * zero] {
                    let (got, case) = at(off);
                    assert!(
                        matches!(got, Read::Touch | Read::Refused),
                        "{case}: {got:?}"
                    );
                }
                for off in [1.2 * zero, 0.8 * k] {
                    let (got, case) = at(off);
                    let clear = matches!(&got, Read::At(met) if met.is_empty());
                    assert!(clear || got == Read::Refused, "{case}: {got:?}");
                }
                let far = (1e-3 * a.min(c)).max(1.2 * k * a.max(c) / a.min(c));
                let (got, case) = at(far);
                assert_eq!(got, Read::At(Vec::new()), "{case}");
                // Where the body is flatter than the circle's reach the whole
                // circle is inside, and on a long one it comes back over the
                // ridge.
                let far = 4.0 * far;
                let (got, case) = at(-far);
                let curve = conic(p + way * r - n * far, (n, way), (r, r));
                let changes = changes((a, c), &curve);
                let Read::At(found) = &got else {
                    panic!("{case}: {got:?}")
                };
                assert_eq!(found.len(), changes.len(), "{case}: {got:?}");
                crossed += usize::from(!changes.is_empty());
            }
        }
    }
    assert!(crossed >= 30, "{crossed} of 48 cross");
}

/// **A parallel moved along the axis lies on the spheroid by its distance
/// from it**, and a circle that touches a pole from outside does by its own:
/// on it well within `ε`, and past `Kε` neither, though its image on a long
/// body's sphere is still within `ε` there. Moved by less than `ε` it is never
/// read clear of it or crossing.
///
/// Mutants: a constant read on the image alone, and a graze; the form over
/// twice the equator's radius.
#[test]
fn a_conic_off_the_wall_is_not_read_on_it_by_its_image() {
    let (zero, k) = (band().zero(), band().escalate());
    let axis = (frame().axis(), frame().u_ref());
    for (a, c) in RADII {
        // The form's rounding is charged over the ratio.
        if zero < 1e-10 && f64::max(a / c, c / a) > 10.0 {
            continue;
        }
        let s = spheroid((a, c));
        let (least, most) = (a.min(c), a.max(c));
        let both = |curve: &Curve3<f64>| [read::<f64>(curve, &s), read::<Interval>(curve, &s)];
        for v in [0.3_f64, 1.2, 1.5, 1.57] {
            let r = a * v.cos();
            let parallel = |off: f64| {
                let at = frame().origin() + frame().axis() * (c * v.sin() + off);
                both(&conic(at, axis, (r, r)))
            };
            let near = 0.5 * zero * least / most;
            for off in [0.0, near, -near] {
                assert_eq!(
                    parallel(off),
                    [Read::On, Read::On],
                    "({a}, {c}), {v}, {off:e}"
                );
            }
            // The axis meets the wall there at this share of its unit.
            let share = v.sin() * a / (v.sin() * a).hypot(v.cos() * c);
            for off in [1.2 * k / share, -1.2 * k / share] {
                let got = parallel(off);
                let on = |r: &Read| matches!(r, Read::On | Read::Touch);
                assert!(!got.iter().any(on), "({a}, {c}), {v}, {off:e}: {got:?}");
            }
        }
        for off in [0.8 * zero, -0.8 * zero] {
            let (sin, cos) = 0.3_f64.sin_cos();
            let at = frame().origin() + frame().axis() * (c * sin + off);
            let got = read::<f64>(&conic(at, axis, (a * cos, a * cos)), &s);
            assert!(!matches!(got, Read::At(_)), "({a}, {c}), {off:e}: {got:?}");
        }
        let past_the_pole = |off: f64| {
            let r = 0.3 * least * least / most;
            let at = frame().origin() + frame().axis() * (c + off) + frame().u_ref() * r;
            both(&conic(at, axis, (r, r)))
        };
        for got in past_the_pole(0.0) {
            // On a far body so small a circle keeps nearly within the band.
            let far = most > 10.0 * least && matches!(got, Read::Refused | Read::On);
            assert!(far || got == Read::Touch, "({a}, {c}): {got:?}");
        }
        for got in past_the_pole(1.2 * k) {
            let clear = matches!(&got, Read::At(met) if met.is_empty());
            assert!(clear || got == Read::Refused, "({a}, {c}): {got:?}");
        }
    }
}
