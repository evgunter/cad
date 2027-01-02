//! **A section along a closed wall's seam** (`super::on_the_wall`): a
//! closed wall has one seam and its chart two sides there, so the boundary
//! pass reports the line twice and the listing holds it once.
//!
//! The walls are rings of parabolas about the `z` axis, their nets closed
//! at `(1, 0)`, against the plane `y = 0`, which holds that line and the
//! line across from it, about `(−1, 0)`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_face/spline_face.rs",
    "crates/geom-brep/src/pair_section.rs",
    "crates/geom-brep/src/pair_section/spline_implicit.rs",
    "crates/geom-brep/src/ssi/boundary.rs",
];

use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Names as _, Point3, Vec3};

use super::carry_rows::{band, listed, listed_at, pt};
use crate::pair_section::{
    CarriedSection, CarryError, CarryRefusal, ComponentShape, Components, JoinedEnds, LeftAlong,
    PairSection, SectionError, SectionJoint, SectionSiteRead, SiteReading, SiteRefusal, SpanEnd,
    SsiLane, Unjoined, beside_joint,
};
use crate::ssi::{ChartAxis, ChartEnd, ChartSide};

/// The sides of a ring once round.
const SIDES: usize = 8;

/// The controls of `sides` parabolas round the unit circle from `(1, 0)`,
/// each an eighth of a turn, tangent to one another where they meet, and
/// their knots over `[0, 1]`.
fn ring(sides: usize) -> (KnotVector, Vec<(f64, f64)>) {
    let half = std::f64::consts::PI / SIDES as f64;
    let mut control: Vec<(f64, f64)> = (0..=2 * sides)
        .map(|k| {
            let r = if k % 2 == 0 { 1.0 } else { 1.0 / half.cos() };
            let (s, c) = (half * k as f64).sin_cos();
            (r * c, r * s)
        })
        .collect();
    // The ends on the axis are there to the bit.
    control[0] = (1.0, 0.0);
    control[2 * sides] = if sides == SIDES {
        (1.0, 0.0)
    } else {
        (-1.0, 0.0)
    };
    let mut knots = vec![0.0; 3];
    for k in 1..sides {
        knots.extend([k as f64 / sides as f64; 2]);
    }
    knots.extend([1.0; 3]);
    (KnotVector::clamped(knots, 2).unwrap(), control)
}

/// The wall of height one on [`ring`], its last column moved by `gap`
/// along `x` and weighted `last`.
fn tube(sides: usize, gap: f64, last: f64) -> Surface<f64> {
    let (ku, ring) = ring(sides);
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let end = ring.len() - 1;
    let (control, weights) = ring
        .iter()
        .enumerate()
        .flat_map(|(k, &(x, y))| {
            let (x, w) = if k == end { (x + gap, last) } else { (x, 1.0) };
            [0.0, 1.0].map(|z| (pt(x, y, z), w))
        })
        .unzip();
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(ku, kv, control, weights).unwrap(),
    ))
}

/// The wall closed both ways: a ring of radius three swept by one of
/// radius one.
fn torus() -> Surface<f64> {
    let (knots, ring) = ring(SIDES);
    let control: Vec<Point3<f64>> = ring
        .iter()
        .flat_map(|&(x, y)| {
            ring.iter()
                .map(move |&(out, up)| pt((3.0 + out) * x, (3.0 + out) * y, up))
        })
        .collect();
    let weights = vec![1.0; control.len()];
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(knots.clone(), knots, control, weights).unwrap(),
    ))
}

/// The plane `y = 0`, which holds the `z` axis.
fn upright() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(pt(0.0, 0.0, 0.0), Vec3::unit_y(), Vec3::unit_x()),
    }
}

/// The plane `z = 0`.
fn level() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(pt(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// `section`, carried.
fn carried(section: &PairSection<f64>) -> Result<CarriedSection<f64>, CarryError> {
    section.carry(Some(SsiLane::marched()), band())
}

/// The side of the chart `fixed` holds at `end`.
fn side(fixed: ChartAxis, end: ChartEnd) -> ChartSide {
    ChartSide { fixed, end }
}

/// The sides each listed component reaches, in the listing's order.
fn reaches(section: &PairSection<f64>) -> Vec<Vec<ChartSide>> {
    let Components::Counted(components) = section.components() else {
        panic!("a whole reading lists its components");
    };
    components
        .iter()
        .map(|c| match c.shape {
            ComponentShape::Open { ends } => ends.rims[0].or(ends.rims[1]).sides().collect(),
            _ => Vec::new(),
        })
        .collect()
}

/// The chart's four sides.
fn all_sides() -> Vec<ChartSide> {
    crate::ssi::boundary::SIDES.to_vec()
}

/// **The seam of a wall closed in one channel is listed once, on both its
/// sides, and reaches the other channel's two**, in either operand order:
/// the plane through the axis cuts the tube along its seam and along the
/// line across from it, and the two are carried. The seam's middle reads on
/// one of them alone.
///
/// Red against: the two regions listed as two arcs (the carry refuses
/// `PadsMeet`), and a listing that names the seam's sides alone.
#[test]
fn a_tubes_seam_is_one_line_from_end_to_end() {
    let (p, w) = (upright(), tube(SIDES, 0.0, 1.0));
    for (what, section) in [
        ("the plane first", listed(&p, &w)),
        ("the wall first", listed(&w, &p)),
    ] {
        let seams = reaches(&section)
            .into_iter()
            .filter(|r| *r == all_sides())
            .count();
        assert_eq!(
            (reaches(&section).len(), seams),
            (2, 1),
            "{what}: {:?}",
            reaches(&section)
        );
        let carried = carried(&section).unwrap_or_else(|e| panic!("{what}: it carries: {e:?}"));
        let on = |q| {
            carried
                .components()
                .iter()
                .filter(|c| matches!(c.reads(q, band()), Ok(Some(_))))
                .count()
        };
        for q in [pt(1.0, 0.0, 0.5), pt(-1.0, 0.0, 0.5)] {
            assert_eq!(on(q), 1, "{what}: {q:?} reads on one line");
        }
    }
}

/// **A wall closed both ways lists either seam once**: the plane `y = 0`
/// holds the ring's `u` seam, and `z = 0` its `v` seam, each with the
/// circle across from it. Each seam's line reaches all four sides, and none
/// of them bounds the wall.
///
/// Red against: a rule for one channel alone.
#[test]
fn a_wall_closed_both_ways_lists_either_seam_once() {
    let w = torus();
    for (what, p) in [("the u seam", upright()), ("the v seam", level())] {
        let section = listed(&p, &w);
        let seams = reaches(&section)
            .into_iter()
            .filter(|r| *r == all_sides())
            .count();
        assert_eq!(
            (reaches(&section).len(), seams),
            (2, 1),
            "{what}: {:?}",
            reaches(&section)
        );
        carried(&section).unwrap_or_else(|e| panic!("{what}: it carries: {e:?}"));
    }
}

/// **A wall that closes within the band folds its seam the same**: its last
/// column half and 0.9 of the band's zero from its first, along the plane
/// and off it, whose two sides' rows are not one curve to the bit. Where
/// only one of the sides is within the band of the plane there is nothing
/// to fold, and that side's line stays listed.
///
/// Red against: a closure asked to the bit; a fold where a region lies on
/// one side alone.
#[test]
fn a_seam_that_closes_within_the_band_is_one_line() {
    let e = band().zero();
    let folded = |w: &Surface<f64>, p: &Surface<f64>| {
        let section = listed(p, w);
        let all = |r: &Vec<ChartSide>| *r == all_sides();
        (
            reaches(&section).len(),
            reaches(&section).iter().filter(|r| all(r)).count(),
        )
    };
    for gap in [0.5 * e, -0.5 * e, 0.9 * e] {
        assert_eq!(
            folded(&tube(SIDES, gap, 1.0), &upright()),
            (2, 1),
            "{gap:e} along it"
        );
    }
    // The ring's ends stand off the plane by these.
    let off = |first: f64, last: f64| {
        let Surface::Nurbs(net) = tube(SIDES, 0.0, 1.0) else {
            unreachable!("a tube is a spline")
        };
        let mut control = net.control().to_vec();
        let end = control.len();
        for (k, by) in [(0, first), (1, first), (end - 2, last), (end - 1, last)] {
            control[k].y += by * e;
        }
        let (u, v) = (net.knot_values_u().clone(), net.knot_values_v().clone());
        Surface::Nurbs(std::sync::Arc::new(
            NurbsSurface::new(u, v, control, net.weights().to_vec()).unwrap(),
        ))
    };
    assert_eq!(
        folded(&off(0.5, -0.4), &upright()),
        (2, 1),
        "either side of it"
    );
    let one = listed(&upright(), &off(1.5, 0.6));
    assert!(
        reaches(&one).contains(&vec![side(ChartAxis::U, ChartEnd::High)]),
        "one side alone in the band: {:?}",
        reaches(&one)
    );
}

/// **The seam's line is read off the side whose row is certified**, the low
/// one where both are, with one reach either way.
///
/// Red against: the high side's row dropped with the low side's refused.
#[test]
fn a_seam_with_one_certified_side_is_listed_off_it() {
    use crate::ssi::{SsiBoundaryContact, SsiError};
    let (p, w) = (upright(), tube(SIDES, 0.0, 1.0));
    let pose = super::SplineImplicitPose::of(&w, &p).expect("a spline wall and a plane");
    let reading = crate::ImplicitSection::of(&p, pose.net(), pose.domain(), band()).unwrap();
    for (unread, off) in [
        (None, ChartEnd::Low),
        (Some(ChartEnd::Low), ChartEnd::High),
        (Some(ChartEnd::High), ChartEnd::Low),
    ] {
        let mut rows = reading.region_rows().unwrap();
        for r in &mut rows {
            let SsiBoundaryContact::Side { side: s, .. } = r.region else {
                panic!("the seam is on both sides: {r:?}")
            };
            assert!(matches!(r.row, Some(Ok(_))), "{s:?} is certified");
            if Some(s.end) == unread {
                r.row = Some(Err(SsiError::PairRowTangent));
            }
        }
        let lines = super::on_the_wall(&rows, pose.net(), band());
        let [(line, reach)] = &lines[..] else {
            panic!("{unread:?} unread: one line: {lines:?}")
        };
        let on = matches!(line.region, SsiBoundaryContact::Side { side: s, .. } if s.end == off);
        assert!(
            on && matches!(line.row, Some(Ok(_))),
            "{unread:?} unread: {line:?}"
        );
        assert_eq!(reach.sides().collect::<Vec<_>>(), all_sides(), "{unread:?}");
    }
}

/// **A seam's circle on a wall closed both ways reads all round**, inside
/// each span of its row; and at a knot between two of them, where the row's
/// knots allow a bend that its bound on the curvature cannot rule out, it
/// refuses the site by name
/// (`work/sectarms/a-site-on-a-seams-row-at-a-double-knot-refuses-its-bend.md`).
#[test]
fn a_seams_circle_reads_inside_each_span() {
    let Surface::Nurbs(net) = torus() else {
        unreachable!("a torus of splines")
    };
    let carried = carried(&listed(&upright(), &torus())).unwrap();
    for k in 0..16 {
        let v = f64::from(k) / 16.0;
        let read = carried.site(net.eval(0.0, v), band());
        let held = match &read {
            Ok(SiteReading::AtJoint(_)) => k == 0,
            Ok(SiteReading::OnArc(_)) => k % 2 == 1,
            Err(SiteRefusal::Escalated(at)) => {
                k % 2 == 0 && k > 0 && format!("{at:?}").contains("SiteFootBend")
            }
            _ => false,
        };
        assert!(held, "at {v}: {read:?}");
    }
}

/// **An open wall's two sides are two lines**: half the ring, its sides the
/// plane's two lines a diameter apart, each its own component and on its own
/// side alone.
///
/// Red against: the sides folded without asking whether the wall closes.
#[test]
fn an_open_walls_two_sides_are_two_lines() {
    let section = listed(&upright(), &tube(SIDES / 2, 0.0, 1.0));
    assert_eq!(
        reaches(&section),
        [ChartEnd::Low, ChartEnd::High].map(|end| vec![side(ChartAxis::U, end)]),
    );
    carried(&section).unwrap_or_else(|e| panic!("it carries: {e:?}"));
}

/// **A wall not decided closed keeps its two sides**, and two arcs that
/// close to each other are no carried section: the ring's last column 3ε
/// from its first, a gap the band does not decide, and its last column of
/// another weight, one line of points on two curves.
///
/// Red against: a wall taken as closed where its closure is not decided.
#[test]
fn a_wall_not_decided_closed_keeps_its_two_sides() {
    let gap = 3.0 * band().zero();
    for (what, w) in [
        ("a gap", tube(SIDES, gap, 1.0)),
        ("a weight", tube(SIDES, 0.0, 2.0)),
    ] {
        let section = listed(&upright(), &w);
        for end in [ChartEnd::Low, ChartEnd::High] {
            assert!(
                reaches(&section).contains(&vec![side(ChartAxis::U, end)]),
                "{what}: {:?}",
                reaches(&section)
            );
        }
        let refused = carried(&section);
        assert!(
            matches!(
                refused,
                Err(CarryError::Refused(CarryRefusal::PadsMeet { .. }))
            ),
            "{what}: {refused:?}"
        );
    }
}

/// The joints of `section`: the ends joined at each, or why they are not.
fn joints(section: &PairSection<f64>) -> Vec<Result<[(usize, SpanEnd); 2], Unjoined>> {
    let of = |j: &SectionJoint<f64>| j.joined.map(|at| at.ends);
    section.joints().iter().map(of).collect()
}

/// The plane `z = h`, leaned about the seam's point there so that its
/// normal is `(0, lean, 1)`: it holds `(1, 0, h)` whatever `lean` is.
fn across(h: f64, lean: f64) -> Surface<f64> {
    let normal = Vec3::new(0.0, lean, 1.0).normalize();
    Surface::Plane {
        frame: geom::Frame::new(pt(1.0, 0.0, h), normal, Vec3::unit_x()),
    }
}

/// Whether each listed component is a loop.
fn loops(section: &PairSection<f64>) -> Vec<bool> {
    let Components::Counted(components) = section.components() else {
        panic!("a whole reading lists its components");
    };
    let is_loop = |shape| matches!(shape, ComponentShape::Loop);
    components.iter().map(|c| is_loop(c.shape)).collect()
}

/// **A section that goes once round a closed wall is a loop, and has no
/// joint**, in either operand order: a site on the seam is a place on it as
/// any other, and so is one beside the seam, 1.5, 5 and 9 of the band's zero
/// to either side, at its own foot.
///
/// Red against: the ring listed as the arc between its crossings of the
/// seam, whose sites there refuse for which end they are.
#[test]
fn a_section_once_round_a_closed_wall_is_a_loop_with_no_joint() {
    let (p, w) = (across(0.4, 0.0), tube(SIDES, 0.0, 1.0));
    let e = band().zero();
    for (what, section) in [
        ("the plane first", listed(&p, &w)),
        ("the wall first", listed(&w, &p)),
    ] {
        assert_eq!(loops(&section), [true], "{what}");
        assert_eq!(joints(&section), [], "{what}");
        let carried = carried(&section).unwrap_or_else(|e| panic!("{what}: it carries: {e:?}"));
        for k in [0.0, 1.5, 5.0, 9.0, -1.5, -5.0, -9.0] {
            let site = pt(1.0, k * e, 0.4);
            let read = carried.site(site, band());
            let Ok(SiteReading::OnArc(foot)) = read else {
                panic!("{what}, {k} zeros off: {read:?}");
            };
            let on = carried.components()[foot.component].carrier().eval(foot.t);
            assert!((on - site).norm() <= 1.5 * e, "{what}, {k} zeros off");
        }
    }
}

/// A closed wall six high about the `z` axis, near the unit cylinder, whose
/// seam swings round it to either side on the way up: [`ring`] at thirteen
/// heights, each turned, and smooth across them.
fn swung() -> Surface<f64> {
    let (ku, ring) = ring(SIDES);
    let turns = [0, 1, 2, 3, 2, 1, 0, -1, -2, -3, -2, -1, 0].map(|k| 0.4 * f64::from(k));
    let mut kv = vec![0.0; 3];
    kv.extend((0..=10).map(|k| f64::from(k) / 10.0));
    kv.extend([1.0; 3]);
    let kv = KnotVector::clamped(kv, 3).unwrap();
    let height = |j: usize| 6.0 * crate::carrier_image::greville(kv.knots(), 3)[j];
    let control: Vec<_> = ring
        .iter()
        .flat_map(|&(x, y)| {
            let at = |(j, turn): (usize, &f64)| {
                let (s, c) = turn.sin_cos();
                pt(x * c - y * s, x * s + y * c, height(j))
            };
            turns.iter().enumerate().map(at).collect::<Vec<_>>()
        })
        .collect();
    let weights = vec![1.0; control.len()];
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(ku, kv, control, weights).unwrap(),
    ))
}

/// **A section that crosses a closed wall's seam three times on its way round
/// is three arcs, joined there**, and no arc is taken for the whole of it:
/// one of them runs from one side of the chart to the other, as a ring does,
/// between two points of the seam.
///
/// Red against: a loop certified through two points of the seam. That its
/// ends are asked to be one point first (`MarchRead::RingReturn`) only spares
/// the fit: with the question left out the certificate refuses that loop, and
/// this row stands.
#[test]
fn a_section_three_times_over_the_seam_is_three_arcs() {
    let normal = Vec3::new(0.0, 2.0, 1.0).normalize();
    let p = Surface::Plane {
        frame: geom::Frame::new(pt(0.0, 0.0, 3.0), normal, Vec3::unit_x()),
    };
    let section = listed(&p, &swung());
    assert_eq!(loops(&section), [false; 3]);
    let met: Vec<_> = joints(&section)
        .into_iter()
        .map(|j| j.unwrap_or_else(|e| panic!("the arcs are joined: {e:?}")))
        .collect();
    assert_eq!(met.len(), 3, "{met:?}");
    assert!(met.iter().all(|[a, b]| a.0 != b.0), "{met:?}");
}

/// **A wall closed both ways joins a line along one of its seams across the
/// other**: of the ring's two level circles the one off the `v` seam is
/// marched, a loop, and the one on it is the seam's line, whose start and end
/// are one point of the `u` seam. A germ there rides the start one way and
/// the end the other.
///
/// Red against: the ends of a line along a seam not asked; the two ends
/// listed the other way round.
#[test]
fn a_line_along_one_seam_is_joined_at_the_other() {
    let section = listed(&level(), &torus());
    assert_eq!(loops(&section), [true, false]);
    assert_eq!(
        joints(&section),
        [Ok([(1, SpanEnd::Start), (1, SpanEnd::End)])]
    );
    let carried = carried(&section).unwrap_or_else(|e| panic!("it carries: {e:?}"));
    let at = pt(4.0, 0.0, 0.0);
    let Ok(SiteReading::AtJoint(ends)) = carried.site(at, band()) else {
        panic!("the seam's point is read at the joint");
    };
    let up = |dir| {
        let (foot, up) = carried.leaving(&ends, dir, band()).unwrap();
        let carrier = carried.components()[foot.component].carrier();
        let near = foot.t + if up { 1e-3 } else { -1e-3 };
        let (on, next) = (carrier.eval(foot.t), carrier.eval(near));
        assert!(
            (on - at).norm() < 1e-6 && (next - on).dot(dir) > 0.0,
            "the arc leaves the seam along {dir:?}"
        );
        up
    };
    assert_ne!(up(Vec3::unit_y()), up(-Vec3::unit_y()));
    assert!(
        carried.leaving(&ends, Vec3::unit_z(), band()).is_err(),
        "no arc leaves along the seam"
    );
}

/// **A wall not decided closed has no joints**: its sides are rims.
///
/// Red against: sides matched by distance alone.
#[test]
fn an_open_wall_has_no_joints() {
    let gap = 3.0 * band().zero();
    for (what, w) in [
        ("half a ring", tube(SIDES / 2, 0.0, 1.0)),
        ("a gap", tube(SIDES, gap, 1.0)),
        ("a weight", tube(SIDES, 0.0, 2.0)),
    ] {
        // At the least ε the gap's wall runs out of image rounds
        // (`work/pcert/a-wall-that-gapes-by-a-few-eps-at-the-least-eps-runs-out-of-image-rounds.md`).
        let section = match listed_at(&across(0.4, 0.0), &w) {
            Err(SectionError::Spent(_)) if what == "a gap" && band().zero() < 1e-11 => continue,
            read => read.unwrap_or_else(|e| panic!("{what} reads whole: {e:?}")),
        };
        assert_eq!(joints(&section), [], "{what}");
    }
}

/// **Only a wall that closes has its loop closed, whichever way round its
/// chart lies**: a level plane's arc runs once round a tube closed along `v`,
/// or along `u`, and is a loop where the wall is closed. Where it gapes by
/// 3 ε the arc ends on the seam's two sides, as near each other in space, and
/// is neither a loop nor joined.
///
/// Red against: a march asked whether it is back at its seed by its distance
/// in space alone (the gaping wall refuses `ClosureReturn`); a ring read
/// without asking whether the wall closes.
#[test]
fn a_loop_round_a_wall_closes_only_where_the_wall_does_either_way_round() {
    let other_way = |w: Surface<f64>| match w {
        Surface::Nurbs(net) => Surface::Nurbs(std::sync::Arc::new(net.transposed())),
        w => panic!("a tube is a net: {w:?}"),
    };
    for (gap, closes) in [(0.0, true), (3.0 * band().zero(), false)] {
        let tube = || tube(SIDES, gap, 1.0);
        for (what, w) in [("along u", tube()), ("along v", other_way(tube()))] {
            // As in `an_open_wall_has_no_joints`.
            let section = match listed_at(&across(0.4, 0.0), &w) {
                Err(SectionError::Spent(_)) if !closes && band().zero() < 1e-11 => continue,
                read => read.unwrap_or_else(|e| panic!("{what}, open by {gap:e}: {e:?}")),
            };
            assert_eq!(loops(&section), [closes], "{what}, open by {gap:e}");
            let sides = if closes { 0 } else { 2 };
            assert_eq!(reaches(&section)[0].len(), sides, "{what}, open by {gap:e}");
            assert_eq!(joints(&section), [], "{what}, open by {gap:e}");
        }
    }
}

/// **A section that leaves the seam nearly along it is not joined**, since
/// which side it leaves on is in doubt: the plane that holds the seam,
/// turned about its middle. The two ends are handed to the rule here, since
/// the march refuses such a section before it lists one, as a branch of no
/// length.
///
/// Red against: the seam's direction not asked.
#[test]
fn a_section_nearly_along_the_seam_is_not_joined() {
    let w = tube(SIDES, 0.0, 1.0);
    let read = |by: f64| {
        let normal = Vec3::new(0.0, 1.0, -by).normalize();
        let p = Surface::Plane {
            frame: geom::Frame::new(pt(1.0, 0.0, 0.5), normal, Vec3::unit_x()),
        };
        let pose = super::SplineImplicitPose::of(&p, &w).unwrap();
        let end = |k, sense: f64| super::SeamEnd {
            at: (k, SpanEnd::Start),
            point: pt(1.0, 0.0, 0.5),
            leaves: Vec3::new(0.0, by, 1.0).normalize() * sense,
            along: 0.5,
        };
        let lever = pose.ball().lever();
        super::joined(
            &pose,
            ChartAxis::U,
            (&end(0, 1.0), &end(1, -1.0)),
            lever,
            band(),
        )
        .map(|joined| joined.ends)
    };
    let e = band().zero();
    for by in [0.0, 0.3 * e, 3.0 * e] {
        assert_eq!(read(by), Err(Unjoined::Along), "turned by {by:e}");
    }
    for by in [100.0 * e, 0.5] {
        assert_eq!(
            read(by),
            Ok([(0, SpanEnd::Start), (1, SpanEnd::Start)]),
            "turned by {by:e}"
        );
    }
}

/// **Two arcs that cross the seam beside each other are each joined to
/// itself or not at all**, from nought to thirty of the band's zero apart,
/// each arc's own two ends apart by a third of it: never the one to the
/// other, nor either where the other's end is not decided apart.
///
/// Red against: the first end within the band taken as the partner; an
/// in-band end taken as apart.
#[test]
fn two_arcs_side_by_side_at_the_seam_are_never_joined_to_each_other() {
    let e = band().zero();
    let band_end = band().escalate() / e;
    let slip = Vec3::new(0.3 * e, 0.0, 0.0);
    for k in 0..=120 {
        let apart = 0.25 * f64::from(k);
        let low = [pt(1.0, 0.0, 0.4), pt(1.0, 0.0, 0.4 + apart * e)];
        let high = low.map(|p| p + slip);
        let want = if apart.hypot(0.3) > band_end {
            [Ok(0), Ok(1)]
        } else {
            [Err(Unjoined::Partner); 2]
        };
        for (order, h, want) in [
            ("in order", high, want),
            ("turned round", [high[1], high[0]], [want[1], want[0]]),
        ] {
            assert_eq!(
                super::partners(&low, &h, band()),
                want,
                "{apart} of the band's zero apart, {order}"
            );
        }
    }
}

/// **A third arc that comes in at a joint leaves nothing joined**: two ends
/// on one side are one point with the one on the other.
///
/// Red against: a pairing read from one side alone.
#[test]
fn a_third_arc_at_the_seam_leaves_nothing_joined() {
    let at = pt(1.0, 0.0, 0.4);
    let other = pt(1.0, 0.0, 0.6);
    assert_eq!(
        super::partners(&[at, at, other], &[at, other], band()),
        [Err(Unjoined::Partner), Err(Unjoined::Partner), Ok(1)]
    );
    assert_eq!(
        super::partners(&[at, other], &[at, at, other], band()),
        [Err(Unjoined::Partner), Ok(2)]
    );
}

/// **A section that bends at the seam is not joined**: a drop's two sides
/// meet at a corner there.
///
/// Red against: the turn between the two directions not asked.
#[test]
fn a_section_that_bends_at_the_seam_is_not_joined() {
    let ring = [(1.0, 0.0), (0.2, 0.8), (-1.0, 0.0), (0.2, -0.8), (1.0, 0.0)];
    let ku =
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = ring
        .iter()
        .flat_map(|&(x, y)| [pt(x, y, 0.0), pt(x, y, 1.0)])
        .collect();
    let drop = Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(ku, kv, control, vec![1.0; 10]).unwrap(),
    ));
    let section = listed(&across(0.4, 0.0), &drop);
    assert_eq!(joints(&section), [Err(Unjoined::Bend)]);
}

/// **Two arcs that leave the seam either way are joined at it, and carried**:
/// planes that lean far enough to run off the wall's rims before they are
/// once round. The joint reads as itself, a site clear of it on its own arc,
/// and one beside it, which reads on both, refuses by its distance from it.
///
/// Red against: joints read off one arc's two ends alone; two arcs held
/// apart at their joint (the carry refuses `PadsMeet`).
#[test]
fn two_arcs_that_meet_at_the_seam_are_joined() {
    let w = tube(SIDES, 0.0, 1.0);
    for (h, lean) in [(0.4, 2.0), (0.3, 0.5), (0.45, 3.0)] {
        let section = listed(&across(h, lean), &w);
        assert_eq!(
            joints(&section),
            [Ok([(0, SpanEnd::Start), (1, SpanEnd::Start)])],
            "leaning by {lean}"
        );
        let carried = carried(&section).unwrap_or_else(|e| panic!("lean {lean}: {e:?}"));
        let along = Vec3::new(0.0, 1.0, -lean).normalize();
        let e = band().zero();
        assert!(matches!(
            carried.site(pt(1.0, 0.0, h), band()),
            Ok(SiteReading::AtJoint(_))
        ));
        let mut arcs = Vec::new();
        let clear = 0.1 * e.sqrt();
        for by in [-clear, clear] {
            let p = pt(1.0, 0.0, h) + along * by;
            let read = carried.site(p, band());
            let Ok(SiteReading::OnArc(foot)) = read else {
                panic!("lean {lean}, {by:e} from the joint: {read:?}");
            };
            arcs.push(foot.component);
        }
        assert!(arcs == [0, 1] || arcs == [1, 0], "{arcs:?}");
        for k in [1.5, 3.0, 9.0, 11.0, 15.0, 40.0, 100.0] {
            for (by, own) in [(-k * e, arcs[0]), (k * e, arcs[1])] {
                let read = carried.site(pt(1.0, 0.0, h) + along * by, band());
                let held = match &read {
                    Ok(SiteReading::OnArc(foot)) => k > 9.0 && foot.component == own,
                    Err(SiteRefusal::Escalated(_)) => k < 40.0,
                    _ => false,
                };
                assert!(held, "lean {lean}, {by:e} from the joint: {read:?}");
            }
        }
    }
}

/// **A site read on both arcs of two joints refuses by the nearer**: two arcs
/// that close a loop across the seam meet twice there. The joints stand 15 and
/// 40 of the band's zero from the site, listed either way round and joined
/// either way round, and another pair's stands nearer than both.
///
/// Red against: the first joint listed taken; the farthest; another pair's.
#[test]
fn a_site_beside_two_joints_refuses_by_the_nearer() {
    let e = band().zero();
    let site = pt(1.0, 0.0, 0.4);
    let off = |k: f64, (i, j): (usize, usize)| {
        let point = pt(1.0, 0.0, 0.4 + k * e);
        let ends = JoinedEnds {
            ends: [(i, SpanEnd::Start), (j, SpanEnd::End)],
            dir: Vec3::new(0.0, 1.0, 0.0),
        };
        (point, ends)
    };
    let (near, far, other) = (off(15.0, (0, 1)), off(40.0, (1, 0)), off(12.0, (1, 2)));
    for joints in [[near, far, other], [other, far, near], [far, near, other]] {
        for arcs in [(0, 1), (1, 0)] {
            let refusal = beside_joint(site, &joints, arcs, band());
            let Some(SiteRefusal::Escalated(at)) = refusal else {
                panic!("the two are joined: {refusal:?}");
            };
            let (lo, hi) = at.reading().margin.bounds().expect("a distance");
            assert!(
                (lo - 15.0 * e).abs() < 0.1 * e && (hi - 15.0 * e).abs() < 0.1 * e,
                "{arcs:?}: {lo:e} to {hi:e}"
            );
        }
    }
    assert!(beside_joint(site, &[near, far, other], (0, 2), band()).is_none());
}

/// **A germ beside a joint rides the arc it leaves the joint along, from its
/// own place on it**, 1.5, 5 and 9 of the band's zero from the joint of two
/// arcs. Leaving away from the joint
/// it stands on that arc, and the reading is the site's own foot by the arc's
/// end there. Leaving toward the joint it stands past that arc's end, and the
/// reading refuses by its distance from the joint, as one that names no
/// direction does. A chord's end reads the same ([`EndsAt::foot`]).
///
/// Red against: the arc named by the other direction; a place taken at the
/// arc's end though it is not decided there.
#[test]
fn a_germ_beside_a_joint_stands_on_the_arc_it_leaves_along() {
    let w = tube(SIDES, 0.0, 1.0);
    let e = band().zero();
    for lean in [2.0, 3.0] {
        let q = pt(1.0, 0.0, 0.4);
        let carried = carried(&listed(&across(0.4, lean), &w)).expect("it carries");
        let along = Vec3::new(0.0, 1.0, -lean).normalize();
        for (k, side) in [1.5, 5.0, 9.0]
            .into_iter()
            .flat_map(|k| [(k, 1.0), (k, -1.0)])
        {
            let what = format!("lean {lean}, {k} zeros to {side}");
            let site = q + along * (side * k * e);
            let refused = |read: Result<_, SiteRefusal>, what: &str| match read {
                Err(SiteRefusal::Escalated(at)) => assert_eq!(
                    at.reading().predicate,
                    SectionSiteRead::SiteAtJoint.predicate(),
                    "{what}"
                ),
                read => panic!("{what}: {read:?}"),
            };
            refused(carried.site(site, band()).map(|_| ()), &what);
            refused(carried.left(site, along * -side, band()).map(|_| ()), &what);

            let left = carried.left(site, along * side, band());
            let Ok(LeftAlong::Arc { foot, up: Some(up) }) = left else {
                panic!("{what}: {left:?}");
            };
            let on = &carried.components()[foot.component];
            let (lo, hi) = on.span();
            assert!(
                (on.carrier().eval(foot.t) - site).norm() < 0.1 * e,
                "{what}"
            );
            assert!((foot.t - if up { lo } else { hi }).abs() < 0.1, "{what}");
            let heads = on.carrier().ders1(foot.t).1.dot(along * side);
            assert_eq!(heads > 0.0, up, "{what}");

            let ends = || carried.joints_of(foot.component).at(site, band()).unwrap();
            assert!(
                ends().beside().is_some() && ends().at() == [false; 2],
                "{what}"
            );
            let own = ends().foot(on, site, up, band()).unwrap();
            assert_eq!(own.to_bits(), foot.t.to_bits(), "{what}");
            refused(ends().foot(on, site, !up, band()).map(|_| ()), &what);
        }
    }
}

/// **A germ that leaves a joint nearly along the seam names no arc**, at the
/// joint and beside it: its side of the seam is in the band.
///
/// Red against: the arc picked by a side that is not decided.
#[test]
fn a_germ_nearly_along_the_seam_names_no_arc() {
    let carried = carried(&listed(&across(0.4, 2.0), &tube(SIDES, 0.0, 1.0))).expect("it carries");
    let along = Vec3::new(0.0, 1.0, -2.0_f64).normalize();
    let square = Vec3::new(0.0, 2.0, 1.0).normalize();
    let e = band().zero();
    for by in [0.0, 5.0, -5.0] {
        for tilt in [3.0, -3.0] {
            let dir = square + along * (tilt * e / carried.lever().length());
            let read = carried.left(pt(1.0, 0.0, 0.4) + along * (by * e), dir, band());
            let Err(SiteRefusal::Escalated(at)) = &read else {
                panic!("{by} zeros off, tilted {tilt}: {read:?}");
            };
            assert_eq!(
                at.reading().predicate,
                SectionSiteRead::JointHeading.predicate()
            );
        }
    }
}
