//! **A root the walk found past a span's end, read by the end rule**
//! ([`super::cross()`], `cross::place_past`). A conic near one lying on
//! the surface (a Villarceau circle of a torus, or a cylinder's
//! cross-section turned a little) crosses it shallowly; the arc starts a
//! little past the crossing, or stops a little before it, its end on the
//! surface. The walk places the crossing's root on its monotone piece,
//! with no test of its steepness (`crate::conic_distance`); where the run
//! from the root to that end is decided on the surface, the end is owed
//! that meeting (C5's end rule, [`crate::curve_pair::Span::place_root`]).
//!
//! The band is stated: what the end rule reads of a run, on, off or
//! neither, is read at this band, not at every session ε.

#![allow(clippy::unwrap_used, clippy::panic)]

use crate::curve_face::carrier_distance::EndRunRead;
use geom::{Curve3, Surface};
use geom_core::{Band, Point3, Tol, Vec3};

use super::conic_oracle::exact::truth;
use super::cross::{Meeting, Place};
use super::{Held, OnSpan, cross};
use crate::curve_pair::{Span, SpanEnd};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

fn frame() -> geom::Frame<f64> {
    geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
}

fn torus(major: f64, minor: f64) -> Surface<f64> {
    Surface::Torus {
        frame: frame(),
        ring: geom::RingTorus::fixture(major, minor, Tol::witness()),
    }
}

fn wall(radius: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: frame(),
        radius: geom::Radius::fixture(radius, Tol::witness()),
    }
}

/// The plane frame of the torus `(major, minor)`'s Villarceau circles.
fn villarceau_frame(major: f64, minor: f64) -> geom::Frame<f64> {
    let tilt = (minor / major).asin();
    let n = Vec3::new(tilt.sin(), 0.0, tilt.cos()).normalize();
    geom::Frame::new(Point3::new(0.0, minor, 0.0), n, n.orthonormal_basis().0)
}

/// The Villarceau circle of the torus `(major, minor)`, its radius off by
/// `off`: it crosses the torus shallowly.
fn near_villarceau(major: f64, minor: f64, off: f64) -> Curve3<f64> {
    Curve3::Circle(geom::Circle::new(
        villarceau_frame(major, minor),
        geom_core::Size::fixture(major + off),
    ))
}

/// The ellipse in a Villarceau circle's plane, its semi-axes off the
/// circle's radius by `1e-7` each way: it crosses the torus shallowly four
/// times, on the ellipse × torus door.
fn near_villarceau_ellipse(major: f64, minor: f64) -> Curve3<f64> {
    Curve3::Ellipse(geom::Ellipse::new(
        villarceau_frame(major, minor),
        geom_core::Size::fixture(major + 1e-7),
        geom_core::Size::fixture(major - 1e-7),
    ))
}

/// A cross-section circle of the cylinder of radius `radius`, turned by
/// `1e-3` rad and its radius `1e-6` larger: it crosses the wall shallowly
/// four times, on the conic × quadric door.
fn turned_section(radius: f64) -> Curve3<f64> {
    let n = Vec3::new(1e-3, 0.0, 1.0).normalize();
    Curve3::Circle(geom::Circle::new(
        geom::Frame::new(Point3::origin(), n, n.orthonormal_basis().0),
        geom_core::Size::fixture(radius + 1e-6),
    ))
}

/// The arc of two radians ending `past` metres along the carrier from the
/// true crossing `root`, on `end`'s side: starting past it, or stopping
/// before it.
fn arc_beside(carrier: &Curve3<f64>, root: f64, end: SpanEnd, past: f64) -> (f64, f64) {
    let along = past / carrier.conic().unwrap().speed_hi();
    match end {
        SpanEnd::Start => (root + along, root + along + 2.0),
        SpanEnd::Stop => (root - along - 2.0, root - along),
    }
}

/// The meetings `cross` reads on `params`, found ones of a refusal too,
/// and whether it refused.
fn read(
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
    params: (f64, f64),
) -> (Vec<Meeting<f64>>, bool) {
    match cross(&Span::new(carrier, params), surface, band()) {
        Ok(found) => (found.meetings, false),
        Err(refusal) => (refusal.found, true),
    }
}

/// Whether `m` is `end`'s meeting by its run, its place the walk's root:
/// bisected on its monotone piece, or located where a door's meter
/// refuses its place.
fn located_at(m: &Meeting<f64>, end: SpanEnd) -> bool {
    matches!(m.on_span, OnSpan::Joined { end: e, .. } if e == end)
        && matches!(
            m.place,
            Place::Proposed(p) if matches!(p.held(), Held::Located(_) | Held::Bisected(_))
        )
}

/// On R 1 / r 0.25 and R 100 / r 0.01, each crossing of the circle, the
/// arc starting 1e-6 m past it, and the arc stopping 1e-6 m before it:
/// that end's one meeting, by its run, the walk's located root its place.
#[test]
fn an_arc_ending_just_beside_a_shallow_crossing_meets_at_that_end() {
    for (major, minor) in [(1.0, 0.25), (100.0, 0.01)] {
        let surface = torus(major, minor);
        let carrier = near_villarceau(major, minor, -1e-7);
        let roots = truth(&carrier, &surface).roots;
        assert!(
            !roots.is_empty(),
            "R {major} / r {minor}: the circle crosses the torus"
        );
        for &root in &roots {
            for end in [SpanEnd::Start, SpanEnd::Stop] {
                let params = arc_beside(&carrier, root, end, 1e-6);
                let at_end = match end {
                    SpanEnd::Start => params.0,
                    SpanEnd::Stop => params.1,
                };
                let (d, ..) =
                    super::carrier_distance::distance(&surface, carrier.eval(at_end)).unwrap();
                let what = format!("R {major} / r {minor} at {root}, {end:?}");
                assert!(
                    d.abs() < band().zero(),
                    "{what}: the end stands on the surface ({d:e})"
                );
                let (meetings, refused) = read(&carrier, &surface, params);
                assert!(
                    !refused,
                    "{what}: answered, got a refusal finding {meetings:?}"
                );
                let at: Vec<_> = meetings
                    .iter()
                    .filter(|m| m.on_span.end() == Some(end))
                    .collect();
                assert!(
                    at.len() == 1 && located_at(at[0], end),
                    "{what}: one meeting at the end, the located root's by its run, got {meetings:?}"
                );
            }
        }
    }
}

/// The located root on the other doors that walk a slack meter: a turned
/// cross-section of a cylinder of radius 100 (conic × quadric), and the
/// near-Villarceau ellipse on R 1 / r 0.25 (ellipse × torus), each arc
/// ending 1e-5 m (the cylinder) or 1e-6 m (the ellipse) beside a crossing.
/// The end's meeting is the located root's, answered or found beside the
/// refusal another crossing's window makes.
#[test]
fn a_located_root_beside_an_end_meets_there_on_the_quadric_and_ellipse_doors() {
    let cases = [
        (
            "a turned section of a cylinder",
            turned_section(100.0),
            wall(100.0),
            1e-5,
        ),
        (
            "a near-Villarceau ellipse",
            near_villarceau_ellipse(1.0, 0.25),
            torus(1.0, 0.25),
            1e-6,
        ),
    ];
    for (name, carrier, surface, past) in &cases {
        let roots = truth(carrier, surface).roots;
        assert!(!roots.is_empty(), "{name}: the conic crosses the surface");
        for &root in &roots {
            for end in [SpanEnd::Start, SpanEnd::Stop] {
                let (meetings, _) = read(carrier, surface, arc_beside(carrier, root, end, *past));
                assert!(
                    meetings.iter().any(|m| located_at(m, end)),
                    "{name} at {root}, {end:?}: the end's meeting is the located root's, got {meetings:?}"
                );
            }
        }
    }
}

/// The three carriers the end-rule rows read: the near-Villarceau circles
/// on R 100 / r 0.01 and on R 1 / r 0.25 (both reviews' stand-offs) and
/// the near-Villarceau ellipse on R 100 / r 0.01.
fn three_carriers() -> [(&'static str, Curve3<f64>, Surface<f64>); 3] {
    [
        (
            "the circle on R 100 / r 0.01",
            near_villarceau(100.0, 0.01, -1e-7),
            torus(100.0, 0.01),
        ),
        (
            "the circle on R 1 / r 0.25",
            near_villarceau(1.0, 0.25, -1e-7),
            torus(1.0, 0.25),
        ),
        (
            "the ellipse on R 100 / r 0.01",
            near_villarceau_ellipse(100.0, 0.01),
            torus(100.0, 0.01),
        ),
    ]
}

/// Arcs starting 1e-5 to 1e-2 m past a shallow crossing, or stopping as
/// far before it, at every crossing of [`three_carriers`]. Where that end
/// stands inside the zero band (ε 1e-9) by the exact oracle's distance,
/// C5's end rule owes it a meeting, or a refusal, never an answer without
/// one, at either end alike. Near the crossing the run from the root to
/// the end is certified on the torus and the end meets by it; farther out
/// the run is not certified within its budget, and the walk's root is
/// refused over the run (`cross::place_by_runs`), where a two-valued run
/// reading answered no meeting. The row closes on the count of each.
#[test]
fn a_root_beside_an_end_meets_there_or_refuses() {
    let mut met = [0usize; 2];
    let mut refused_at = [0usize; 2];
    for (name, carrier, surface) in &three_carriers() {
        let exact = truth(carrier, surface);
        assert!(
            !exact.roots.is_empty(),
            "{name}: the conic crosses the torus"
        );
        for &root in &exact.roots {
            for end in [SpanEnd::Start, SpanEnd::Stop] {
                for past in [
                    1e-5, 1e-4, 2.5e-4, 2.9e-4, 3.16e-4, 5e-4, 1e-3, 1.2e-3, 3e-3, 1e-2,
                ] {
                    let params = arc_beside(carrier, root, end, past);
                    let at = if end == SpanEnd::Start {
                        params.0
                    } else {
                        params.1
                    };
                    if exact.distance_at(at).abs() > band().zero() {
                        continue;
                    }
                    let (meetings, refused) = read(carrier, surface, params);
                    let at_end: Vec<_> = meetings
                        .iter()
                        .filter(|m| m.on_span.end() == Some(end))
                        .collect();
                    let what = format!("{name} at {root}, {end:?} {past:e} past");
                    let k = usize::from(end == SpanEnd::Stop);
                    match (refused, at_end.len()) {
                        (_, 1) => {
                            assert!(
                                located_at(at_end[0], end),
                                "{what}: the end's meeting is the root's by its run, got {meetings:?}"
                            );
                            met[k] += 1;
                        }
                        (true, 0) => refused_at[k] += 1,
                        _ => {
                            panic!("{what}: an answer with no meeting at the end, got {meetings:?}")
                        }
                    }
                }
            }
        }
    }
    assert_eq!(
        (met, refused_at),
        (MET_AT_AN_END, REFUSED_AT_AN_END),
        "(met, refused) at (start, stop)"
    );
}

/// What [`a_root_beside_an_end_meets_there_or_refuses`] reads at the
/// start and at the stop: the same at each, the carriers' crossings being
/// read the same way from either side.
const MET_AT_AN_END: [usize; 2] = [39, 39];
/// The refusals of the same row, at the start and at the stop.
const REFUSED_AT_AN_END: [usize; 2] = [59, 59];

/// The circles of the first row started 0.3 rad past the crossing, the
/// start off the surface past the band: no meeting at the start, the
/// end decided off and its run not read.
#[test]
fn an_arc_starting_off_the_surface_past_a_crossing_meets_nothing_there() {
    for (major, minor) in [(1.0, 0.25), (100.0, 0.01)] {
        let surface = torus(major, minor);
        let carrier = near_villarceau(major, minor, -1e-7);
        for &root in &truth(&carrier, &surface).roots {
            let params = arc_beside(&carrier, root, SpanEnd::Start, 0.3 * major);
            let (d0, ..) =
                super::carrier_distance::distance(&surface, carrier.eval(params.0)).unwrap();
            assert!(
                d0.abs() > band().escalate(),
                "R {major} / r {minor} at {root}: the start stands off the surface ({d0:e})"
            );
            let (meetings, _) = read(&carrier, &surface, params);
            assert!(
                meetings
                    .iter()
                    .all(|m| m.on_span.end() != Some(SpanEnd::Start)),
                "R {major} / r {minor} at {root}: no meeting at the start, got {meetings:?}"
            );
        }
    }
}

/// **An arc whose end stands in the band's gap past a shallow crossing
/// reads its run to that end as not joined**
/// (`carrier_distance::run_within_reading`, the
/// arm naming the open half of
/// `work/splice/an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out.md`).
/// The near-Villarceau circle on R 1 / r 0.25 and the ellipse on
/// R 100 / r 0.01, every crossing, the arc starting 1e-2 to 1 m past it
/// or stopping as far before it, where the exact oracle stands that end
/// in the gap (ε 1e-9 to 1e-8). The end decides nothing, and an
/// uncertified run to it reads as not joined: no meeting at that end,
/// and no refusal over it, each answer passing
/// `conic_oracle::settled_meetings` (which owes no meeting to an end in
/// the gap). What an end in the gap is owed is the issue's open question;
/// this row pins that it is read as not joined, not an answer to it.
#[test]
fn an_arc_ending_in_the_bands_gap_reads_its_run_as_not_joined() {
    let cases = [
        (
            "the circle on R 1 / r 0.25",
            near_villarceau(1.0, 0.25, -1e-7),
            torus(1.0, 0.25),
        ),
        (
            "the ellipse on R 100 / r 0.01",
            near_villarceau_ellipse(100.0, 0.01),
            torus(100.0, 0.01),
        ),
    ];
    let mut read_in_gap = [0usize; 2];
    for (name, carrier, surface) in &cases {
        let exact = truth(carrier, surface);
        for &root in &exact.roots {
            for end in [SpanEnd::Start, SpanEnd::Stop] {
                for k in 0..40 {
                    let past = 1e-2 * 10f64.powf(f64::from(k) / 20.0);
                    let params = arc_beside(carrier, root, end, past);
                    let at = if end == SpanEnd::Start {
                        params.0
                    } else {
                        params.1
                    };
                    let off = exact.distance_at(at).abs();
                    if off <= band().zero() || off > band().escalate() {
                        continue;
                    }
                    read_in_gap[usize::from(end == SpanEnd::Stop)] += 1;
                    let what =
                        format!("{name} at {root}, {end:?} {past:e} past, the end {off:e} off");
                    let found = match cross(&Span::new(carrier, params), surface, band()) {
                        Ok(found) => found.meetings,
                        Err(refusal) => panic!("{what}: refused, {:?}", refusal.windows),
                    };
                    assert!(
                        found.iter().all(|m| m.on_span.end() != Some(end)),
                        "{what}: no meeting at that end, got {found:?}"
                    );
                    super::conic_oracle::settled_meetings(&found, &exact, params, band().zero())
                        .unwrap_or_else(|why| panic!("{what}: {why}"));
                }
            }
        }
    }
    assert_eq!(
        read_in_gap,
        [50, 50],
        "ends in the gap, at the start and the stop"
    );
}

/// **A root inside the span whose runs to both ends are neither on nor
/// off is refused** (`cross::place_by_runs`). Read with no run joined,
/// the root is inside; with both joined, it is joined to both; with one,
/// joined to that end. Where the readings differ the place turns on
/// the runs, and it refuses over both. The pose reaches it on a line
/// hugging a wall (`pose_rows::a_higher_order_contact_escalates_on_kappa`);
/// here `place_by_runs` is handed a reading that leaves every run
/// uncertified, on an arc whose ends and root stand apart by their
/// chords.
#[test]
fn a_root_inside_with_both_runs_uncertified_is_refused() {
    use super::carrier_distance::{Run, RunReading};
    use super::cross::{PlaceWhy, place_by_runs};
    let carrier = near_villarceau(100.0, 0.01, -1e-7);
    let span = Span::new(&carrier, (0.0, 1.0));
    let uncertified = |_: Run<f64>| RunReading::Uncertified(None);
    match place_by_runs(&span, 0.5, &uncertified, band()) {
        Err(PlaceWhy::Unjoined(None, (r0, r1))) => assert!(
            r0 <= 0.0 && r1 >= 1.0,
            "the refusal covers both runs, got ({r0}, {r1})"
        ),
        other => panic!("refused over both runs, got {other:?}"),
    }
    // One end's run on and the other's uncertified: the place turns on
    // the one, and refuses over it alone.
    let start_on = |run: Run<f64>| {
        if run.root.min(run.end) <= 0.0 {
            RunReading::On
        } else {
            RunReading::Uncertified(None)
        }
    };
    match place_by_runs(&span, 0.5, &start_on, band()) {
        Err(PlaceWhy::Unjoined(None, (r0, r1))) => assert!(
            r0 >= 0.5 - 1e-12 && r1 >= 1.0,
            "the refusal covers the stop's run, got ({r0}, {r1})"
        ),
        other => panic!("refused over the stop's run, got {other:?}"),
    }
}

/// **A run whose middle stands in the band's gap reads neither on nor
/// off** (`carrier_distance::run_reading`): uncertified, with the gap
/// reading's diagnosis. The near-Villarceau circle on R 1 / r 0.25, the
/// run between its two crossings, which bulges 1e-7 m off the torus at
/// its middle by the exact oracle, read at ε 3e-8: both ends are true
/// roots, within the zero, and the middle is in the gap.
#[test]
fn a_run_whose_middle_is_in_the_gap_is_uncertified() {
    use super::carrier_distance::{Run, RunReading, run_reading};
    let (carrier, surface) = (near_villarceau(1.0, 0.25, -1e-7), torus(1.0, 0.25));
    let band = Band::new(3e-8, 3e-7).unwrap();
    let exact = truth(&carrier, &surface);
    let [r0, r1] = exact.roots[..] else {
        panic!("two crossings, got {:?}", exact.roots)
    };
    let middle = exact.distance_at(0.5 * (r0 + r1)).abs();
    assert!(
        middle > band.zero() && middle < band.escalate(),
        "the middle stands in the gap, {middle:e} m off"
    );
    let read = run_reading(&surface, &carrier, Run { root: r0, end: r1 }, band);
    // The diagnosis quoted is the widest piece's: the whole run's middle.
    let at_middle = super::carrier_distance::distance(
        &surface,
        carrier.eval(geom::mid_param(r0.min(r1), r0.max(r1))),
    )
    .map(|(dist, ..)| {
        geom_core::k_stats::decide(
            super::carrier_distance::EndRunRead::At,
            geom_core::Margin::of(dist),
            band,
        )
        .map_err(geom_core::Escalation::erased)
    });
    let Some(Err(widest)) = at_middle else {
        panic!("the run's middle reads in the gap, got {at_middle:?}")
    };
    assert_eq!(
        read,
        RunReading::Uncertified(Some(widest)),
        "the run reads uncertified, quoting its middle's diagnosis"
    );
}

/// **A run reads alike along its carrier and along the carrier turned
/// end for end.** The circle of radius 1 near a Villarceau circle of the
/// torus R 1 / r 0.25, ε 1e-9: the run's first middle stands 2.26ε off,
/// in the gap, its left half within 10.6ε, and its right half reaches 41ε
/// off. Read from either end the run is off.
#[test]
fn a_run_off_past_a_stretch_in_the_gap_reads_alike_from_either_end() {
    use super::carrier_distance::{Run, RunReading, run_reading};
    let band = band();
    let surface = torus(1.0, 0.25);
    let circle = |turn: f64| {
        Curve3::Circle(geom::Circle::new(
            geom::Frame::new(
                Point3::new(
                    -5.394_822_480_091_442e-12,
                    0.249_999_999_223_397_77,
                    2.550_715_758_550_252_7e-8,
                ),
                Vec3::new(0.249_999_985_296_826_57, 0.0, 0.968_245_840_348_197_2) * turn,
                Vec3::new(
                    -0.242_349_996_994_912_8,
                    -0.968_168_844_457_555_6,
                    0.062_574_496_228_794_44,
                ),
            ),
            geom_core::Size::fixture(0.999_999_996_775_222_9),
        ))
    };
    let (a, b) = (3.581_415_678_010_538, 9.817_477_041_295_106);
    let there = run_reading(&surface, &circle(1.0), Run { root: a, end: b }, band);
    let back = run_reading(&surface, &circle(-1.0), Run { root: -a, end: -b }, band);
    assert_eq!(back, RunReading::Off, "read from the far end");
    assert_eq!(there, back, "the same run, its carrier turned");
}

/// **A span that leaves the surface between two of its points reads so
/// from either point** (`carrier_distance::between`), the level walk's
/// answer and not the order its pieces are met in. A circle near a
/// Villarceau circle of the torus R 2.90 / r 1.01, ε 1e-9: both ends of
/// the run within ε, its middle in the gap, and its far stretch 34ε off
/// on a dense sample. A depth-first walk read it leaving from one end
/// and undecided from the other.
#[test]
fn a_span_leaving_past_a_stretch_in_the_gap_leaves_from_either_point() {
    use super::carrier_distance::{Between, between, distance};
    let band = band();
    let surface = torus(2.898_661_985_419_954_2, 1.007_148_398_540_184_6);
    let circle = |turn: f64| {
        Curve3::Circle(geom::Circle::new(
            geom::Frame::new(
                Point3::new(
                    7.613_150_953_685_19e-9,
                    1.007_148_392_464_656_5,
                    -8.118_614_451_508_048e-9,
                ),
                Vec3::new(
                    0.347_452_853_866_303_76,
                    -8.148_784_138_271_647e-9,
                    0.937_697_453_521_209_6,
                ) * turn,
                Vec3::new(
                    0.937_697_453_521_209_6,
                    -4.462_670_279_281_467e-9,
                    -0.347_452_853_866_303_87,
                ),
            ),
            geom_core::Size::fixture(2.898_661_991_996_392),
        ))
    };
    let (a, b) = (1.876_830_340_537_840_8, 7.762_361_845_090_937);
    let off = |t: f64| {
        distance(&surface, circle(1.0).eval(t)).map_or(f64::INFINITY, |(dist, ..)| dist.abs())
    };
    assert!(
        off(a) <= band.zero() && off(b) <= band.zero(),
        "both ends within the zero"
    );
    let middle = off(geom::mid_param(a, b));
    assert!(
        middle > band.zero() && middle < band.escalate(),
        "the middle in the gap, {middle:e}"
    );
    let peak = (0..=1000)
        .map(|i| off(a + (b - a) * f64::from(i) / 1000.0))
        .fold(0.0, f64::max);
    assert!(peak > band.escalate(), "the run passes Kε, {peak:e}");
    let there = between(&surface, &circle(1.0), (a, b), band);
    let back = between(&surface, &circle(-1.0), (-b, -a), band);
    assert!(
        matches!((there, back), (Between::Leaves, Between::Leaves)),
        "leaves from either point, got {there:?} and {back:?}"
    );
}

/// **A run whose first middle stands in the band's gap but which leaves
/// the surface reads off** (`carrier_distance::run_reading`): a point
/// decided off answers the run, wherever the walk meets it. The circle of
/// radius √2 about `(0, 0, 1)` in the `xz` plane against the wall of
/// radius `1 + 0.9ε`, at ε 1e-9: the run from the carrier's root near
/// `(−1, 0, 0)` to its point `(1, 0, 2)` holds both ends within the zero,
/// and its middle lands beside the carrier's crossing near `(1, 0, 0)`,
/// 1.35ε inside, in the gap. The run passes `(√2, 0, 1)`, 0.41 m off.
/// The arc from the circle's top to `(1, 0, 2)`, a dome's meridian on a
/// tube flush within ε, answers.
#[test]
fn a_run_reaching_off_past_a_middle_in_the_gap_reads_off() {
    use super::carrier_distance::{Run, RunReading, run_reading};
    use core::f64::consts::{FRAC_PI_4, PI};
    let band = band();
    let radius = 1.0 + 0.9 * band.zero();
    let surface = wall(radius);
    let carrier = Curve3::Circle(geom::Circle::new(
        geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_y(), Vec3::unit_z()),
        geom_core::Size::fixture(2.0_f64.sqrt()),
    ));
    let off = |t: f64| {
        let p = carrier.eval(t);
        p.x.hypot(p.y) - radius
    };
    let (end, root) = (FRAC_PI_4, 1.25 * PI + 0.9 * band.zero());
    let middle = off(0.5 * (end + root));
    assert!(
        off(end).abs() <= band.zero() && off(root).abs() <= band.zero(),
        "both ends within the zero, {:e} and {:e}",
        off(end),
        off(root)
    );
    assert!(
        middle.abs() > band.zero() && middle.abs() < band.escalate(),
        "the run's middle in the gap, {middle:e}"
    );
    let reading = run_reading(&surface, &carrier, Run { root, end }, band);
    assert_eq!(reading, RunReading::Off, "the run reaches 0.41 m off");
    let (meetings, refused) = read(&carrier, &surface, (0.0, FRAC_PI_4));
    assert!(
        !refused,
        "the meridian against the wall answers: {meetings:?}"
    );
}

/// **An end on the surface held by a near root, beside a far root whose
/// run to it leaves the surface, keeps only the near root's meeting**
/// (`cross::place_by_runs`). The near-Villarceau ellipse on R 10 / r 1,
/// ε 1e-9, every crossing, the arc of two radians starting 1e-6 to 2e-3 m
/// past it or stopping as far before it, the end within ε by the exact
/// oracle. A near root's run to the end reads on, and the end has its
/// meeting. A second root 1.57 rad along has a run to the same end whose
/// first middle stands just under Kε, in the gap, and which reaches past
/// Kε further along: the run reads off, that root does not join the end,
/// and every arc answers, passing `conic_oracle::settled_meetings`.
#[test]
fn a_far_roots_run_leaving_the_surface_beside_a_held_end_reads_off() {
    let (carrier, surface) = (near_villarceau_ellipse(10.0, 1.0), torus(10.0, 1.0));
    let exact = truth(&carrier, &surface);
    let mut answered = 0usize;
    for &root in &exact.roots {
        for end in [SpanEnd::Start, SpanEnd::Stop] {
            for past in [1e-6, 1e-5, 1e-4, 1e-3, 2e-3] {
                let params = arc_beside(&carrier, root, end, past);
                let at = if end == SpanEnd::Start {
                    params.0
                } else {
                    params.1
                };
                assert!(
                    exact.distance_at(at).abs() <= band().zero(),
                    "the end is on the surface"
                );
                let what = format!("at {root}, {end:?} {past:e} past");
                let found = cross(&Span::new(&carrier, params), &surface, band())
                    .unwrap_or_else(|refusal| panic!("{what}: answers, got {refusal:?}"));
                super::conic_oracle::settled_meetings(
                    &found.meetings,
                    &exact,
                    params,
                    band().zero(),
                )
                .unwrap_or_else(|why| panic!("{what}: {why}"));
                answered += 1;
            }
        }
    }
    assert_eq!(answered, 60, "every crossing, both ends, five offsets");
}
