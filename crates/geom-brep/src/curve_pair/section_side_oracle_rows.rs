//! **A leg's section side of a searched crossing, against an oracle**
//! ([`OnSurface::meet`]): a curved cubic spline edge with an interior
//! knot crosses a cylinder generator's plane `y = 0` shallowly, and what
//! the reading answers is held to the edge's own points, evaluated here
//! by a de Boor recurrence on the unit domain that shares no code with
//! the kernel's.
//!
//! The edge's parameter runs over `[at, at + 1]`. At `at = 10⁹` every
//! scalar of it is `at + k·2⁻²³`, so `t − at` is exact and the oracle
//! reads the edge at the very scalars the reader does: the two adjacent
//! scalars about the plane's crossing, `2.4e-7` apart along the edge.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::NurbsCurve3;
use geom_core::spline::KnotVector;
use geom_core::{Dual64, Point3, Real};

use super::on_surface::{MeetRefusal, Met, OnEdge};
use super::section_side_rows::{met, point};
use crate::curve_face::Door;
use crate::curve_pair::SpanEnd;

/// The unit knots of the edge: a cubic with one simple interior knot.
const KNOTS: [f64; 9] = [0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];

/// The Greville abscissae of [`KNOTS`].
const GREVILLE: [f64; 5] = [0.0, 1.0 / 6.0, 0.5, 5.0 / 6.0, 1.0];

/// The sine the edge crosses the plane at.
const SINE: f64 = 1e-3;

/// The scalar step of a parameter in `[10⁹, 10⁹ + 1]`.
const STEP: f64 = 1.0 / 8_388_608.0;

/// The edge's control points `(x, y)`: `y` is `SINE·(u − root)` (the
/// Greville net of a line, to rounding), `x` is `2(u − root)` bent by
/// `bend` on its second and fourth points, then moved so the edge's
/// point at `root` stands at `x0`.
fn net(root: f64, x0: f64, bend: f64) -> [(f64, f64); 5] {
    let bends = [0.0, bend, 0.0, -0.5 * bend, 0.0];
    let bent: [(f64, f64); 5] = core::array::from_fn(|i| {
        let along = GREVILLE[i] - root;
        (2.0 * along + bends[i], SINE * along)
    });
    let (at_root, _) = at_unit(&bent, root);
    bent.map(|(x, y)| (x - at_root + x0, y))
}

fn edge(at: f64, net: &[(f64, f64); 5]) -> NurbsCurve3<f64> {
    let kv = KnotVector::clamped(KNOTS.iter().map(|k| at + k).collect(), 3).unwrap();
    let points = net.iter().map(|&(x, y)| Point3::new(x, y, 0.3)).collect();
    NurbsCurve3::new(kv, points, vec![1.0; 5]).unwrap()
}

/// The oracle: the edge's `(x, y)` at the unit parameter `u`, by de
/// Boor's recurrence on [`KNOTS`].
fn at_unit(net: &[(f64, f64); 5], u: f64) -> (f64, f64) {
    let span = if u < 0.5 { 3 } else { 4 };
    let mut d: Vec<(f64, f64)> = (0..=3).map(|j| net[j + span - 3]).collect();
    for r in 1..=3 {
        for j in (r..=3).rev() {
            let (lo, hi) = (KNOTS[j + span - 3], KNOTS[j + 1 + span - r]);
            let a = (u - lo) / (hi - lo);
            d[j] = (
                (1.0 - a) * d[j - 1].0 + a * d[j].0,
                (1.0 - a) * d[j - 1].1 + a * d[j].1,
            );
        }
    }
    d[3]
}

/// What a point at `x` reads of the generator's half-plane `x > 0` at
/// the rows' band `(1e-9, 1e-8)`: `None` in the band's gap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Own,
    Mirror,
    Axis,
}

fn side(x: f64) -> Option<Side> {
    match x.abs() {
        a if a > 1e-8 => Some(if x > 0.0 { Side::Own } else { Side::Mirror }),
        a if a < 1e-9 => Some(Side::Axis),
        _ => None,
    }
}

/// A point too near one of the band's two edges for the oracle to say
/// which side of it the reader's own arithmetic lands on.
fn at_an_edge(x: f64) -> bool {
    [1e-9, 1e-8].iter().any(|e| (x.abs() - e).abs() < 1e-12)
}

/// What the oracle says a reading of every candidate answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Want {
    Kept {
        sided: bool,
    },
    Dropped,
    Reach,
    Section,
    /// The door left the crossing in a window of its own, for a reason
    /// other than its reach.
    Window,
}

fn want(sides: &[Option<Side>]) -> Want {
    // A gap at any scalar is the section's refusal; two definite halves
    // are the reach's; the axis beside one half is what the reading
    // cannot tell, as the axis alone is.
    let Some(sides) = sides.iter().copied().collect::<Option<Vec<Side>>>() else {
        return Want::Section;
    };
    let has = |s| sides.contains(&s);
    match (has(Side::Own), has(Side::Mirror), has(Side::Axis)) {
        (true, true, _) => Want::Reach,
        (_, _, true) => Want::Kept { sided: false },
        (true, false, false) => Want::Kept { sided: true },
        (false, true, false) => Want::Dropped,
        (false, false, false) => unreachable!("a crossing has a scalar"),
    }
}

/// Where a kept meeting stands: its place on the edge and its point.
type Placed = (OnEdge<f64>, Point3<f64>);

/// What a reading answered, with the meeting's place where it kept one.
fn got<T: Real<Value = f64>>(
    label: &str,
    read: Result<Met<T>, MeetRefusal<T>>,
) -> (Want, Option<Placed>) {
    match read {
        Ok(Met::Meets(m)) => match &m[..] {
            [] => (Want::Dropped, None),
            [one] => (
                Want::Kept { sided: one.sided },
                Some((one.on_edge, one.point)),
            ),
            more => panic!("{label}: one meeting: {more:?}"),
        },
        Err(MeetRefusal::Section(_)) => (Want::Section, None),
        Err(MeetRefusal::Windows { found, windows, .. })
            if found.is_empty()
                && windows.iter().all(|w| {
                    matches!(
                        w.why,
                        crate::curve_face::CrossWhy::Method {
                            door: Door::SplineComposite,
                            ..
                        }
                    )
                }) =>
        {
            let reach = windows.iter().all(|w| {
                matches!(
                    w.why,
                    crate::curve_face::CrossWhy::Method {
                        fault: crate::curve_pair::MeetFault::Unsettled(
                            crate::roots::Unsettled::Reach
                        ),
                        ..
                    }
                )
            });
            (if reach { Want::Reach } else { Want::Window }, None)
        }
        other => panic!("{label}: a reading the oracle names: {other:?}"),
    }
}

/// A dual whose every datum carries a tangent of its own: a reading
/// that let one into a decision would answer apart from its base.
fn leaning(x: f64) -> Dual64 {
    Dual64::new(x, (7.0 * x).sin())
}

/// The roots the rows cross at, each with its edge's bend (bowed
/// `±0.3` m off its chord): beside each end, and on each side of the
/// interior knot within one scalar of it at `10⁹` (the knot `at + 0.5`
/// is itself a scalar there).
const ROOTS: [(f64, f64); 4] = [
    (0.0137, 0.3),
    (0.9871, -0.3),
    (0.5 + 3e-8, -0.3),
    (0.5 - 3e-8, 0.3),
];

/// Where the crossing stands off the axis, in metres: across the two
/// halves, the band, and one scalar step of the far edge.
fn offsets() -> impl Iterator<Item = f64> {
    let coarse = (-8..=8).map(|k| f64::from(k) * 5.3e-8 + 1.7e-10);
    let fine = (-7..=7).map(|k| f64::from(k) * 1.6e-9 + 0.3e-10);
    coarse.chain(fine)
}

/// **At `[10⁹, 10⁹ + 1]` the reading is every candidate's, on a curved
/// edge, beside its ends and at its knot.** The two adjacent scalars
/// about the crossing stand `2.4e-7` apart along the edge. The reading
/// keeps the meeting only where both stand on the generator's half (or
/// both on the axis), drops it only where both stand on the mirror
/// half, refuses the reach where they stand on two, and refuses the
/// section where either is in the band's gap. So a kept sided meeting's
/// true crossing is on the generator's half and a dropped one's is on
/// the mirror half, which the candidate alone does not give.
#[test]
fn a_far_curved_edges_reading_is_both_scalars() {
    let at = 1e9;
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    for (root, bend) in ROOTS {
        {
            for (nth, x0) in offsets().enumerate() {
                let net = net(root, x0, bend);
                // The adjacent scalars about the sign change of `y`.
                let k = (root / STEP).floor();
                let (lo, hi) = (k * STEP, (k + 1.0) * STEP);
                let (below, above) = (at_unit(&net, lo), at_unit(&net, hi));
                assert!(
                    below.1 < 0.0 && above.1 > 0.0,
                    "the oracle's scalars bracket the crossing: {below:?}, {above:?}"
                );
                if at_an_edge(below.0) || at_an_edge(above.0) {
                    continue;
                }
                let label = format!("root {root}, bend {bend}, x0 {x0:e}");
                let wanted = want(&[side(below.0), side(above.0)]);
                let spline = edge(at, &net);
                let (answer, place) = got(&label, met(&spline, at, |x| x));
                assert_eq!(answer, wanted, "{label}: f64 ({below:?}, {above:?})");
                let (leaning, _) = got(&label, met(&spline, at, leaning));
                assert_eq!(
                    leaning, wanted,
                    "{label}: a dual with tangents, as its base"
                );
                // The true crossing is between the two scalars, and `x`
                // rises along the edge there.
                match answer {
                    Want::Kept { sided: true } => assert!(below.0 > 0.0, "{label}"),
                    Want::Dropped => assert!(above.0 < 0.0, "{label}"),
                    _ => {}
                }
                // The candidate handed on is one of the two scalars, and
                // its point the edge's there.
                if let Some((on_edge, p)) = place {
                    let OnEdge::Inside { t } = on_edge else {
                        panic!("{label}: an inside meeting: {on_edge:?}");
                    };
                    let u = t - at;
                    assert!(
                        u == lo || u == hi,
                        "{label}: the candidate {u} of {lo}, {hi}"
                    );
                    let (x, y) = at_unit(&net, u);
                    assert!(
                        (p.x - x).abs() < 1e-14 && (p.y - y).abs() < 1e-14,
                        "{label}: the meeting's point is the edge's at its candidate"
                    );
                }
                // An enclosure build answers nothing the oracle refutes.
                if nth % 4 != 0 {
                    *seen.entry(format!("{wanted:?}")).or_default() += 1;
                    continue;
                }
                match met(&spline, at, point) {
                    Ok(Met::Meets(m)) => match (&m[..], wanted) {
                        ([], Want::Dropped) => {}
                        ([one], Want::Kept { sided }) if one.sided == sided => {}
                        (m, _) => panic!("{label}: Interval answered {m:?}, the oracle {wanted:?}"),
                    },
                    Ok(other) => panic!("{label}: Interval: {other:?}"),
                    Err(_) => {}
                }
                *seen.entry(format!("{wanted:?}")).or_default() += 1;
            }
        }
    }
    // Every answer was drawn: none of the four is vacuous.
    for answer in [
        Want::Kept { sided: true },
        Want::Dropped,
        Want::Reach,
        Want::Section,
    ] {
        assert!(
            seen.get(&format!("{answer:?}")).is_some_and(|&n| n >= 3),
            "{answer:?} is drawn: {seen:?}"
        );
    }
}

/// **At `[0, 1]` the reading is the crossing's own side**, on the same
/// curved edges: a scalar step moves the point `4e-16`, so both scalars
/// stand where the true crossing does, and the answer is that point's.
#[test]
fn a_near_curved_edges_reading_is_its_crossings() {
    let at = 0.0;
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    for (root, bend) in ROOTS {
        {
            for x0 in offsets() {
                let net = net(root, x0, bend);
                let (x, y) = at_unit(&net, root);
                assert!(y.abs() < 1e-15, "the crossing is at the root: {y:e}");
                if at_an_edge(x) {
                    continue;
                }
                let label = format!("root {root}, bend {bend}, x0 {x0:e}");
                let wanted = want(&[side(x)]);
                let spline = edge(at, &net);
                let (answer, place) = got(&label, met(&spline, at, |x| x));
                assert_eq!(answer, wanted, "{label}: f64 (x = {x:e})");
                let (leaning, _) = got(&label, met(&spline, at, leaning));
                assert_eq!(
                    leaning, wanted,
                    "{label}: a dual with tangents, as its base"
                );
                if let Some((on_edge, p)) = place {
                    let OnEdge::Inside { t } = on_edge else {
                        panic!("{label}: an inside meeting: {on_edge:?}");
                    };
                    assert!((t - root).abs() < 1e-14, "{label}: at the root: {t}");
                    assert!((p.x - x).abs() < 1e-14, "{label}: at the crossing");
                }
                *seen.entry(format!("{wanted:?}")).or_default() += 1;
            }
        }
    }
    for answer in [
        Want::Kept { sided: true },
        Want::Kept { sided: false },
        Want::Dropped,
        Want::Section,
    ] {
        assert!(
            seen.get(&format!("{answer:?}")).is_some_and(|&n| n >= 3),
            "{answer:?} is drawn: {seen:?}"
        );
    }
}

/// **A crossing within the band of an end is the end's**, read at the
/// end's own point: on the generator's half it is kept at the end, on
/// the mirror half dropped. At `10⁹` a scalar step is past the band, so
/// the door may leave the crossing in a window instead; it never gives
/// the other answer.
#[test]
fn a_crossing_in_band_of_an_end_reads_at_the_end() {
    for at in [0.0, 1e9] {
        for (root, end) in [(1e-10, SpanEnd::Start), (1.0 - 1e-10, SpanEnd::Stop)] {
            for (x0, wanted) in [(3e-7, Want::Kept { sided: true }), (-3e-7, Want::Dropped)] {
                let label = format!("at {at}, root {root}, x0 {x0:e}");
                let spline = edge(at, &net(root, x0, 0.3));
                let (answer, place) = got(&label, met(&spline, at, |x| x));
                assert!(
                    answer == wanted || (at != 0.0 && matches!(answer, Want::Window | Want::Reach)),
                    "{label}: {answer:?}, the oracle {wanted:?}"
                );
                if let Some((on_edge, _)) = place {
                    assert!(
                        matches!(on_edge, OnEdge::End(e) if e == end),
                        "{label}: at the end: {on_edge:?}"
                    );
                }
            }
        }
    }
}
