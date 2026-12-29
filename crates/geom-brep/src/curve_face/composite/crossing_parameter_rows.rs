//! Where the ring-composite arm's crossing parameter stands along the
//! edge: a crossing is a proposal, read ON the surface within the band's
//! zero, so another admissible candidate may lie bands along the edge
//! from it. The walk states how far ([`crate::curve_face::Along`]), and
//! the table's placement answers for every candidate within that reach,
//! or refuses (`geom-core` README, DL5.2).

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point3, Vec3};

use crate::curve_face::cross::{PlaceWhy, WindowOf, place};
use crate::curve_face::{Along, CrossWhy, OnSpan, cross};
use crate::curve_pair::{MeetFault, Span};
use crate::roots::Unsettled;

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

fn unit(v: Vec3<f64>) -> Vec3<f64> {
    v * (1.0 / v.norm())
}

/// A Bézier carrier of `degree` that is the straight segment from `a`
/// to `b`, its parameter `t ∈ [0, 1]` linear along it.
fn segment(degree: usize, a: Point3<f64>, b: Point3<f64>) -> NurbsCurve3<f64> {
    let mut k = vec![0.0; degree + 1];
    k.extend(vec![1.0; degree + 1]);
    let kv = KnotVector::clamped(k, degree).unwrap();
    #[allow(clippy::cast_precision_loss)]
    let control = (0..=degree)
        .map(|i| a + (b - a) * (i as f64 / degree as f64))
        .collect();
    NurbsCurve3::new(kv, control, vec![1.0; degree + 1]).unwrap()
}

/// The `f64` residual's own sign change on `[0, 1]`, bisected to
/// adjacent scalars.
fn residual_root(net: &NurbsCurve3<f64>, surface: &Surface<f64>) -> f64 {
    let r = |t: f64| crate::implicit_residual(surface, net.eval(t));
    let (mut lo, mut hi) = (0.0, 1.0);
    let left = r(lo) > 0.0;
    for _ in 0..80 {
        let c = 0.5 * (lo + hi);
        if !(lo < c && c < hi) {
            break;
        }
        if (r(c) > 0.0) == left {
            lo = c;
        } else {
            hi = c;
        }
    }
    0.5 * (lo + hi)
}

/// What the arm's walk proposed on `[0, stop]` of `net`, and where the
/// table puts it.
struct Read {
    /// Its reach, in metres along the carrier.
    reach: f64,
    /// Where it puts it for every candidate within the reach: `Err` the
    /// refusal's why.
    every: Result<&'static str, String>,
    /// The table's own answer ([`cross`]): the stored crossing, or that
    /// it refused over a window.
    stored: Option<f64>,
}

/// A scalar's reading of a parameter and of a reach in metres.
type At<T> = (fn(T) -> f64, fn(Along<T>) -> f64);

fn read<T: crate::ScalarLanes + crate::curve_face::StoresCrossing>(
    net: &NurbsCurve3<T>,
    surface: &Surface<T>,
    stop: f64,
    (lo, metres): At<T>,
) -> Read {
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    let span = Span::new(&carrier, (T::zero(), T::from_f64(stop)));
    let walked = super::method(&span, surface, band());
    let reaches = walked.reaches();
    let on = |_| super::super::carrier_distance::RunReading::Off;
    let every = place(&span, &walked.roots, &reaches, &on, band());
    let at = |placed: &crate::curve_face::cross::Placed<T>| {
        placed.meetings.first().map(|m| match m.1 {
            OnSpan::Inside => "inside",
            OnSpan::End(_) => "end",
            OnSpan::Joined { .. } => "joined",
        })
    };
    let every = match (at(&every), every.refused.first()) {
        (Some(at), None) => Ok(at),
        (None, Some((_, PlaceWhy::Reach, _))) => Err("reach".to_owned()),
        (None, Some((_, PlaceWhy::End(gap), _))) => Err(format!("{:?}", gap.diag().predicate)),
        // The walk proposed nothing: its window is the refusal.
        (None, None) if walked.roots.is_empty() => Err(format!("{:?}", walked.windows)),
        (at, refused) => panic!("one root, placed or refused: {at:?} {refused:?}"),
    };
    let stored = match cross(&span, surface, band()) {
        Ok(found) => match found.meetings[..] {
            [m] if matches!(m.on_span, OnSpan::Inside) => Some(lo(m
                .place
                .stored(&span, surface, band())
                .unwrap()
                .into_parts()
                .0)),
            ref other => panic!("one crossing inside: {other:?}"),
        },
        Err(refused) => {
            assert!(
                refused.found.is_empty()
                    && refused.windows.iter().all(|w| matches!(
                        w.why,
                        CrossWhy::Method {
                            fault: MeetFault::Unsettled(Unsettled::Reach | Unsettled::Tangency)
                                | MeetFault::Escalated(_)
                                | MeetFault::Touch(_),
                            ..
                        } | CrossWhy::End { .. }
                    )),
                "a refusal the reach makes: {refused:?}"
            );
            None
        }
    };
    Read {
        reach: reaches.first().map_or(0.0, |&r| metres(r)),
        every,
        stored,
    }
}

/// **A leaf and its witness place a crossing alike, or refuse.** The cubic
/// unit segment crosses the plane at a sine of `10⁻³`, at `t = 0.3`. Its
/// witness (the `f64` net) closes on the crossing to adjacent scalars,
/// and its reach is that float step. The leaf is the same net with every
/// control height widened by `±0.4` of the zero band, so its members'
/// roots spread `0.4·zero / sin` either side of the crossing: the
/// residual's sign is proved nowhere on that stretch, and the leaf's
/// bracket, and its reach, hold all of it, at least eight hundred zero
/// bands. Both store the crossing within a hair of `t = 0.3`, and each
/// stored value lies within the leaf's reach.
///
/// Where the span ends thirty thousand, or 1,005, zero bands past the
/// crossing (the second just off the plane, so no run on the plane joins
/// the crossing to it), both are inside: every member's root stands past
/// the end's escalation. (Read with the band over the sine as its reach,
/// the witness's crossing refused at 1,005.)
#[test]
fn a_leaf_and_its_witness_place_a_crossing_alike_or_refuse() {
    let (sin, t_star, h) = (1e-3, 0.3, 0.4 * ZERO);
    let d = Vec3::new((1.0f64 - sin * sin).sqrt(), 0.0, sin);
    let net = segment(
        3,
        Point3::origin() - d * t_star,
        Point3::origin() + d * (1.0 - t_star),
    );
    let ground = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let point = |x: f64| Interval::from_bounds(x, x);
    let fat = net
        .fixture_at(point)
        .map_points(|q| Point3::new(q.x, q.y, q.z + Interval::from_bounds(-h, h)));
    let fat_ground = ground.fixture_at(geom_core::lift::Stated(&point));
    let both = |stop: f64| {
        (
            read(&net, &ground, stop, (|t| t, |r| r.metres().unwrap_or(0.0))),
            read(
                &fat,
                &fat_ground,
                stop,
                (geom_core::test_support::RawEnds::lo, |r| {
                    r.metres().unwrap_or(0.0)
                }),
            ),
        )
    };

    let (witness, leaf) = both(1.0);
    let (Some(w), Some(l)) = (witness.stored, leaf.stored) else {
        panic!("both are stored on the whole span");
    };
    assert!(
        (w - t_star).abs() < 1e-12 && (l - t_star).abs() < 1e-12,
        "both close on the crossing: {w}, {l}"
    );
    let spread = 2.0 * 0.4 * ZERO / sin;
    assert!(
        witness.reach < 1e-6 * ZERO && (spread..2.0 * spread).contains(&leaf.reach),
        "the witness reaches a float step, the leaf its members' spread: {} and {} zero bands",
        witness.reach / ZERO,
        leaf.reach / ZERO
    );

    for past in [3e4, 1005.0] {
        let (witness, leaf) = both(t_star + past * ZERO);
        assert!(
            witness.every == Ok("inside") && leaf.every == Ok("inside"),
            "an end {past} zero bands on: {:?} {:?}",
            witness.every,
            leaf.every
        );
    }
}

/// A torus of `major` by `minor` radii and a cubic segment that leaves
/// its outer equator at `q` at the sine `sin`, its parameter linear along
/// it, and the segment's length.
fn leaving_the_equator(major: f64, minor: f64, sin: f64) -> (Surface<f64>, NurbsCurve3<f64>, f64) {
    let n = unit(Vec3::new(0.3, 0.5, 0.81));
    let e1 = unit(n.cross(Vec3::unit_z()));
    let e2 = n.cross(e1);
    let q = Point3::new(0.1, 0.2, 0.3);
    // `q` on the outer equator, the carrier along the equator's tangent
    // there, tilted outward.
    let ring = Surface::Torus {
        frame: geom::Frame::new(q - e1 * (major + minor), n, e1),
        ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
    };
    let d = unit(e2 * (1.0f64 - sin * sin).sqrt() + e1 * sin);
    let len = 0.5 * (major + minor) * sin;
    let net = segment(3, q - d * (0.37 * len), q + d * (0.63 * len));
    (ring, net, len)
}

/// **On a ring, thin or not, the crossing is the residual's and its
/// reach is its bracket.** A cubic segment leaves a torus's outer equator
/// at a sine of `10⁻³` or `10⁻²`, on tori of 100 m by 0.1 m, 100 m by
/// 1 cm and 10 m by 1 m. The walk closes on the metred residual's sign
/// change. Posed steep, at `f64` its crossing stands within a twentieth
/// of a zero band of the residual's own root, found here to adjacent
/// scalars, and its reach is that bracket's length, a float step. Posed
/// shallow (the 100 m by 0.1 m ring at `10⁻³`), its bracket is the
/// residual's signs decided past the band, and holds the model's root
/// and the stored crossing, checked exactly. An end cut a hundred
/// thousand zero bands past the crossing, or twice the bracket's reach
/// (twice the band over the sine when steep), leaves the crossing
/// inside; an end half the band over the sine past it reads ON itself,
/// and the end rule's run joins the crossing to it (shallow, by a
/// bracket that keeps the end).
#[test]
fn on_a_ring_the_crossing_is_the_residuals_and_its_reach_its_bracket() {
    for (major, minor, sin) in [
        (100.0, 0.1, 1e-3),
        (100.0, 0.1, 1e-2),
        (100.0, 0.01, 1e-2),
        (10.0, 1.0, 1e-2),
    ] {
        let tag = format!("R {major}, r {minor}, sine {sin}");
        let (ring, net, len) = leaving_the_equator(major, minor, sin);
        let root = residual_root(&net, &ring);
        let off = |t: f64| crate::implicit_residual(&ring, net.eval(t)).abs();
        assert!(
            off(root) < 1e-3 * ZERO,
            "{tag}: the residual's root: {}",
            off(root)
        );
        let at_f64: At<f64> = (|t| t, |r| r.metres().unwrap_or(0.0));
        let whole = read(&net, &ring, 1.0, at_f64);
        let Some(found) = whole.stored else {
            panic!(
                "{tag}: the crossing is stored on the whole span: {:?}",
                whole.every
            );
        };
        assert!(
            off(found) <= ZERO,
            "{tag}: the crossing reads ON: {}",
            off(found)
        );
        let over_sine = ZERO / sin;
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
        let walked = super::method(&Span::new(&carrier, (0.0, 1.0)), &ring, band());
        let shallow = match &walked.held[..] {
            [crate::curve_face::Held::Composite(super::Bracket::Crossing(bisected, closing))] => {
                (*closing == super::Closing::Band).then(|| bisected.ends())
            }
            other => panic!("{tag}: one crossing: {other:?}"),
        };
        let past_ends = if let Some((lo, hi)) = shallow {
            // Posed shallow, the crossing's place is the band's: the
            // bracket holds the model's root and the stored crossing.
            let side = |t: f64| super::enclosure_rows::exact_side(&net, &ring, t);
            assert!(
                side(lo) * side(hi) <= 0 && lo <= found && found <= hi,
                "{tag}: the band bracket ({lo:e}, {hi:e}) holds the exact root and the \
                 stored crossing {found:e}"
            );
            [1e5 * ZERO, 2.0 * (hi - lo) * len]
        } else {
            let along = (found - root).abs() * len;
            assert!(
                along <= 0.05 * ZERO,
                "{tag}: the crossing lies {} zero bands along the edge from the residual's root",
                along / ZERO
            );
            assert!(
                whole.reach < 1e-6 * ZERO,
                "{tag}: the reach is the bracket's, {} zero bands",
                whole.reach / ZERO
            );
            [1e5 * ZERO, 2.0 * over_sine]
        };
        for past in past_ends {
            let far = read(&net, &ring, found + past / len, at_f64);
            assert!(
                far.every == Ok("inside") && far.stored.is_some(),
                "{tag}: an end {} zero bands on: for every candidate {:?}, stored {:?}",
                past / ZERO,
                far.every,
                far.stored
            );
        }
        let span = Span::new(&carrier, (0.0, found + 0.5 * over_sine / len));
        let near = cross(&span, &ring, band()).map(|f| f.meetings);
        // The end rule's run joins the crossing to the end: steep, by its
        // own place; shallow, by a bracket that keeps the end.
        assert!(
            matches!(near.as_deref(), Ok([m]) if matches!(m.on_span, OnSpan::Joined { .. })),
            "{tag}: an end that reads ON, and the crossing is its by the run: {near:?}"
        );
    }
}

/// **At `Interval` the readers answer as at `f64`, or refuse**: the
/// fixtures of the `f64` rows beside this one, every datum a point.
///
/// - Two candidates five escalations apart on a unit-speed carrier, each
///   with a reach of a thousand zero bands: neither is found, a window
///   over both. At `0.3` and `0.7`: two meetings inside.
/// - A polyline that rises at 30° through the plane `1.1` escalations
///   from its crease: its bracket clears the crease, and the crossing is
///   read inside at both scalars.
/// - A shallow line whose zero stands `10⁻¹³` inside the span's end: the
///   end's meeting or a window, never a crossing placed inside.
/// - The thin torus of
///   [`on_a_ring_the_crossing_is_the_residuals_and_its_reach_its_bracket`]
///   (100 m by 0.1 m, sine `10⁻³`), its span cut half the band over the
///   sine past the `f64` crossing, where its end reads ON: no crossing is
///   placed inside, and a window refuses (at `f64` the crossing is the
///   end's, by the end rule's run).
#[test]
fn at_interval_the_readers_answer_as_at_f64_or_refuse() {
    let point = |x: f64| Interval::from_bounds(x, x);
    let lifted =
        |net: &NurbsCurve3<f64>| geom::Curve3::Nurbs(std::sync::Arc::new(net.fixture_at(point)));
    let ground = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
    .fixture_at(geom_core::lift::Stated(&point));
    let unit_span = (point(0.0), point(1.0));
    let on = |_: super::super::carrier_distance::Run<Interval>| {
        super::super::carrier_distance::RunReading::Off
    };

    // Roots apart.
    let carrier = lifted(&segment(3, Point3::origin(), Point3::new(1.0, 0.0, 0.0)));
    let span = Span::new(&carrier, unit_span);
    let along = |t: f64| Along::stated(point(1e-6), (point(t - 1e-6), point(t + 1e-6)));
    let (a, b) = (0.4, 0.4 + 5.0 * 10.0 * ZERO);
    let near = place(
        &span,
        &[point(a), point(b)],
        &[along(a), along(b)],
        &on,
        band(),
    );
    assert!(
        near.meetings.is_empty() && matches!(near.refused[..], [(_, PlaceWhy::Reach, _)]),
        "two candidates within each other's reach are a window"
    );
    let far = place(
        &span,
        &[point(0.3), point(0.7)],
        &[along(0.3), along(0.7)],
        &on,
        band(),
    );
    assert!(
        matches!(far.meetings[..], [(_, OnSpan::Inside), (_, OnSpan::Inside)])
            && far.refused.is_empty(),
        "two crossings far past their reaches are two meetings"
    );

    // A crossing 1.1 escalations from a crease: apart from it at every
    // candidate of the bracket, as at `f64`.
    let (dip, rise) = (
        -1.1 * 10.0 * ZERO * core::f64::consts::FRAC_PI_6.sin(),
        core::f64::consts::FRAC_PI_6.tan(),
    );
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, -1.0),
        Point3::new(0.5, 0.0, dip),
        Point3::new(1.0, 0.0, dip + 0.5 * rise),
    ];
    let creased = NurbsCurve3::new(kv, control, vec![1.0; 3]).unwrap();
    let plain = geom::Curve3::Nurbs(std::sync::Arc::new(creased.clone()));
    let flat = cross(
        &Span::new(&plain, (0.0, 1.0)),
        &Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        },
        band(),
    );
    let carrier = lifted(&creased);
    let span = Span::new(&carrier, unit_span);
    let fat = cross(&span, &ground, band());
    assert!(
        matches!(&flat, Ok(found) if matches!(found.meetings[..], [m] if matches!(m.on_span, OnSpan::Inside)))
            && matches!(&fat, Ok(found) if matches!(found.meetings[..], [m] if matches!(m.on_span, OnSpan::Inside))),
        "a crossing clear of a crease by its bracket is read at both: {flat:?} {fat:?}"
    );

    // A crossing bracketed within the zero of an end that reads ON.
    let root = 1.0 - 1e-13;
    let z = |t: f64| 1e-3 * (t - root);
    let carrier = lifted(&segment(
        3,
        Point3::new(0.0, 0.0, z(0.0)),
        Point3::new(1.0, 0.0, z(1.0)),
    ));
    let span = Span::new(&carrier, unit_span);
    let inside = match cross(&span, &ground, band()) {
        Ok(found) => found
            .meetings
            .iter()
            .any(|m| matches!(m.on_span, OnSpan::Inside)),
        Err(refused) => refused
            .found
            .iter()
            .any(|m| matches!(m.on_span, OnSpan::Inside)),
    };
    assert!(!inside, "the end's meeting or a window, never one inside");

    // The thin torus, its span cut where its end reads ON, half the band
    // over the sine past the crossing: joined to the end at `f64`.
    let (ring, net, len) = leaving_the_equator(100.0, 0.1, 1e-3);
    let at_f64: At<f64> = (|t| t, |r| r.metres().unwrap_or(0.0));
    let whole = read(&net, &ring, 1.0, at_f64);
    let Some(found) = whole.stored else {
        panic!("the f64 crossing is stored on the whole span");
    };
    let carrier = lifted(&net);
    let fat_ring = ring.fixture_at(geom_core::lift::Stated(&point));
    let span = Span::new(
        &carrier,
        (point(0.0), point(found + 0.5 * ZERO / 1e-3 / len)),
    );
    let walked = super::method(&span, &fat_ring, band());
    let placed = place(&span, &walked.roots, &walked.reaches(), &on, band());
    assert!(
        placed
            .meetings
            .iter()
            .all(|m| !matches!(m.1, OnSpan::Inside)),
        "no crossing is placed inside an end within its reach"
    );
    assert!(
        placed
            .refused
            .iter()
            .any(|(_, why, _)| matches!(why, PlaceWhy::Reach | PlaceWhy::End(_)))
            || walked.windows.iter().any(|(_, of, _)| matches!(
                of,
                WindowOf::Stretch(
                    MeetFault::Unsettled(Unsettled::Reach | Unsettled::Tangency)
                        | MeetFault::Touch(_)
                )
            )),
        "and a window refuses by the end's reading or the reach: {:?} {:?}",
        placed.refused,
        walked.windows
    );
}

/// **A point that reads ON is inside a shallow crossing's bracket, and
/// outside a steep one's no candidate, at `f64` and at `Interval`**: on
/// rings thin and fat, a cubic leaving the outer equator at sines from
/// `10⁻³` to `1` is walked at each scalar (at `Interval` every datum a
/// point). Take the farthest point along the edge from the stored
/// crossing whose `f64` residual reads ON (by a scan of twenty thousand
/// steps over three times the band over the sine about it). Where the
/// walk posed the crossing shallow, its bracket is the residual's signs
/// decided past the band, so it holds every point that reads ON, and the
/// door stores that point. Where it posed it steep, the bracket is the
/// residual's proved sign change, and the door refuses the point outside
/// it while it stores the walk's own candidate: the bracket is what the
/// search proved, and only it is stored (`geom-core` README, DL5.2).
#[test]
fn a_point_that_reads_on_is_inside_a_shallow_bracket_or_no_candidate() {
    use crate::curve_face::{Place, StoreRefusal, StoresCrossing};
    fn refused_far<T: crate::ScalarLanes + StoresCrossing>(
        tag: &str,
        net: &NurbsCurve3<T>,
        ring: &Surface<T>,
        farthest: impl Fn(f64) -> f64,
        (lift, lo): (impl Fn(f64) -> T, impl Fn(T::Value) -> f64),
    ) {
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
        let span = Span::new(&carrier, (T::zero(), T::one()));
        let found = cross(&span, ring, band()).unwrap();
        let [meeting] = &found.meetings[..] else {
            panic!("{tag}: one meeting");
        };
        let Place::Proposed(proposal) = meeting.place else {
            panic!("{tag}: a proposal");
        };
        assert!(
            meeting.place.stored(&span, ring, band()).is_ok(),
            "{tag}: the walk's own candidate is stored"
        );
        let far = farthest(lo(proposal.candidate()));
        let moved = Place::Proposed(proposal.moved_to(&carrier, lift(far)));
        let shallow = matches!(
            proposal.held(),
            crate::curve_face::Held::Composite(super::Bracket::Crossing(_, super::Closing::Band))
        );
        if shallow {
            assert!(
                moved.stored(&span, ring, band()).is_ok(),
                "{tag}: the farthest point that reads ON, {far}, is inside the band bracket"
            );
        } else {
            assert!(
                matches!(
                    moved.stored(&span, ring, band()),
                    Err(StoreRefusal::Unadmitted(
                        geom_core::solved::Unadmitted::Outside { .. }
                    ))
                ),
                "{tag}: the farthest point that reads ON, {far}, is refused outside the bracket"
            );
        }
    }
    let point = |x: f64| Interval::from_bounds(x, x);
    for (major, minor, sin) in [
        (100.0, 0.1, 1e-3),
        (100.0, 0.1, 1e-2),
        (1.0, 0.9, 1e-1),
        (1.0, 0.9, 1.0),
        (1.0, 0.5, 1.0),
    ] {
        let tag = format!("R {major}, r {minor}, sine {sin}");
        let (ring, net, len) = leaving_the_equator(major, minor, sin);
        // The farthest point along the edge from `found` whose `f64`
        // residual reads ON, by a scan.
        let farthest = |found: f64| {
            let half = (3.0 * ZERO / sin / len).min(0.3);
            let steps = 20_000;
            (0..=steps)
                .map(|i| {
                    #[allow(clippy::cast_precision_loss)]
                    let t = found - half + 2.0 * half * (i as f64 / steps as f64);
                    t
                })
                .filter(|&t| (0.0..=1.0).contains(&t))
                .filter(|&t| crate::implicit_residual(&ring, net.eval(t)).abs() <= ZERO)
                .fold(found, |far, t| {
                    if (t - found).abs() > (far - found).abs() {
                        t
                    } else {
                        far
                    }
                })
        };
        refused_far(
            &format!("{tag}, f64"),
            &net,
            &ring,
            farthest,
            (|t| t, |t| t),
        );
        refused_far(
            &format!("{tag}, Interval"),
            &net.fixture_at(point),
            &ring.fixture_at(geom_core::lift::Stated(&point)),
            farthest,
            (point, geom_core::test_support::RawEnds::lo),
        );
    }
}

/// **The composite arm answers past the exact binomials.** The straight
/// segment of the ring row (10 m by 1 m, sine `10⁻²`) as a Bézier
/// carrier of rising degree: against a torus the composite has four
/// times the carrier's degree and its slope row `N′D − ND′` twice that
/// less one, so an `f64` holds its binomials exactly through carrier
/// degree 7. Degrees 7, 8, 9 and 20 describe the one segment, and each
/// crosses once inside the span, at the one place. What ends the answers
/// is [`a_composite_past_the_range_is_refused_and_never_clear`].
#[test]
fn the_composite_arm_answers_past_the_exact_binomials() {
    let (ring, cubic, _) = leaving_the_equator(10.0, 1.0, 1e-2);
    let (a, b) = (cubic.eval(0.0), cubic.eval(1.0));
    let mut at = None;
    for degree in [7, 8, 9, 20] {
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(segment(degree, a, b)));
        let found = cross(&Span::new(&carrier, (0.0, 1.0)), &ring, band())
            .unwrap_or_else(|refused| panic!("degree {degree}: {refused:?}"));
        let [m] = &found.meetings[..] else {
            panic!("degree {degree}: one crossing: {:?}", found.meetings);
        };
        assert!(
            matches!(m.on_span, OnSpan::Inside),
            "degree {degree}: {m:?}"
        );
        let here = m.place.point();
        let first = *at.get_or_insert(here);
        assert!(
            here.distance(first) < 1e-9,
            "degree {degree}: {here:?}, {first:?}"
        );
    }
}

/// **A composite whose rows pass the range is refused, typed, and never
/// read as clear.** The segment through a ring, raised: from carrier
/// degree 129 the slope row's degree is past 1029, whose binomials no
/// `f64` holds; at 254 the composite's own coefficients overflow, and an
/// infinite one reads as past any band, though the segment crosses. Each
/// is the arm's limit ([`MeetFault::Unsupported`]) over the whole span,
/// and no answer of no meeting.
#[test]
fn a_composite_past_the_range_is_refused_and_never_clear() {
    let (ring, cubic, _) = leaving_the_equator(100.0, 0.1, 1e-2);
    let (a, b) = (cubic.eval(0.0), cubic.eval(1.0));
    for degree in [129, 254] {
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(segment(degree, a, b)));
        let Err(refused) = cross(&Span::new(&carrier, (0.0, 1.0)), &ring, band()) else {
            panic!("degree {degree}: a composite past the range answers nothing");
        };
        assert!(
            refused.windows.iter().all(|w| matches!(
                w.why,
                CrossWhy::Method {
                    fault: MeetFault::Unsupported { .. },
                    ..
                }
            )) && !refused.windows.is_empty(),
            "degree {degree}: {:?}",
            refused.windows
        );
    }
}
