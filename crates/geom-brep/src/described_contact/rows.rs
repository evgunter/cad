//! Rows of an edge along a fitted band whose support is a cone or a ring
//! torus, on the parts that the fit's own rows are made of and against
//! their oracle.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{
    ApproxSurface, ApproxWindow, BlendForm, Cone, ConeSlope, Curve3, Frame, NormalSide,
    NurbsSurface, Radius, Surface, SurfaceDescription, SurfaceSpec,
};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Tol, Vec3};
use slotmap::SlotMap;

use super::{DescribedContact, Toward};
use crate::blend_fit::kinds::{Body, Case, Oracle, least, parts};
use crate::keys::SurfaceKey;
use crate::{
    BandRow, Bend, BlendFoot, CertifyError, Convexity, CurveSelector, EdgeCurve, EdgeCurveSpec,
    EdgeDescriptionSpec, FaceSense, NurbsLane, PcurveCache, ReachBounds, SideFace, SideImage,
    StatedCurve, Structural, SurfacePair, WedgeRung, WedgeVerdict, WedgeWalk, edge_wedge_over,
};

const FEET: [BlendFoot; 2] = [BlendFoot::First, BlendFoot::Second];

fn band() -> geom_core::Band {
    geom_core::Band::linear(Tol::witness()).unwrap()
}

/// The reach of a body a few centimetres long.
fn reach() -> ReachBounds<'static, f64> {
    ReachBounds::exact(geom_core::test_support::fixture_lever(0.05))
}

/// A band, one of its supports, and the row between them.
struct Edge {
    arena: SlotMap<SurfaceKey, Surface<f64>>,
    band: SurfaceKey,
    across: SurfaceKey,
    foot: BlendFoot,
    row: Curve3<f64>,
}

impl Edge {
    fn of(band: Surface<f64>, across: Surface<f64>, foot: BlendFoot) -> Self {
        let fit = band.approx().unwrap().fit();
        let row = crate::nurbs_iso::boundary_iso_v(fit, foot == BlendFoot::Second).unwrap();
        let mut arena = SlotMap::with_key();
        let (band, across) = (arena.insert(band), arena.insert(across));
        Self {
            arena,
            band,
            across,
            foot,
            row: Curve3::Nurbs(Arc::new(row)),
        }
    }

    fn band_row(&self) -> BandRow {
        BandRow::new(self.pair(), self.band, self.foot).unwrap()
    }

    fn pair(&self) -> SurfacePair {
        SurfacePair::new(self.band, self.across)
    }

    fn certify(&self, carrier: &Curve3<f64>, span: (f64, f64)) -> Result<(), CertifyError> {
        EdgeCurve::certify(
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: self.pair(),
                    selector: CurveSelector::Structural(Structural::BandRow(self.band_row())),
                },
                carrier: StatedCurve::new(carrier.clone()),
                param_start: span.0,
                param_end: span.1,
            },
            carrier.eval(span.0),
            carrier.eval(span.1),
            |k| self.arena.get(k).cloned().ok_or(crate::SurfaceMiss::Stale),
            reach(),
            band(),
            NurbsLane::certified(),
        )
        .map(|_| ())
    }

    fn walk(&self, senses: [FaceSense; 2], (t0, t1): (f64, f64)) -> WedgeWalk<'_, f64> {
        let face = |k, sense| SideFace {
            surface: &self.arena[k],
            sense,
        };
        let on = &self.arena[self.band];
        let image = PcurveCache::certify(self.foot.image(), t0, t1, &self.row, on, band());
        let image = Some(SideImage::of_edge(image.unwrap()));
        let (band, across) = (face(self.band, senses[0]), face(self.across, senses[1]));
        // The plus face lies on the left of the edge, seen from outside.
        let fit = on.approx().unwrap().fit();
        #[allow(clippy::cast_precision_loss)]
        let beside = [0, 1].map(|k| fit.eval(t0, (self.foot.index() as f64 - f64::from(k)).abs()));
        let sign = if senses[0].same_sense() { 1.0 } else { -1.0 };
        let left = (self.normal(t0) * sign).cross(self.row.deriv(t0));
        let (walk, keys) = if left.dot(beside[1] - beside[0]) > 0.0 {
            let walk = WedgeWalk::along_edge(band, across, &self.row, t0, t1);
            (walk.on_charts(image, None), [self.band, self.across])
        } else {
            let walk = WedgeWalk::along_edge(across, band, &self.row, t0, t1);
            (walk.on_charts(None, image), [self.across, self.band])
        };
        let faces = keys.map(|k| (k, &self.arena[k]));
        walk.bounded_by(Some(NurbsLane::certified()))
            .described_by(DescribedContact::read(self.band_row(), faces))
    }

    /// The point at `u` of the band's other row.
    fn across_the_band(&self, u: f64) -> Point3<f64> {
        let fit = self.arena[self.band].approx().unwrap().fit();
        #[allow(clippy::cast_precision_loss)]
        let other = 1.0 - self.foot.index() as f64;
        fit.eval(u, other)
    }

    fn wedge(&self, senses: [FaceSense; 2], span: (f64, f64)) -> WedgeVerdict {
        edge_wedge_over(&self.walk(senses, span), reach(), band())
    }

    /// The band's chart normal at `u` of the row.
    fn normal(&self, u: f64) -> Vec3<f64> {
        let fit = self.arena[self.band].approx().unwrap().fit();
        #[allow(clippy::cast_precision_loss)]
        let jet = fit.ders(u, self.foot.index() as f64);
        jet.du.cross(jet.dv).normalize()
    }
}

/// The band of `case` as the kernel fits it, to `eps`.
fn fitted(case: &Case, eps: f64) -> Surface<f64> {
    let (fit, _) = case.fitted(eps).unwrap();
    Surface::Approx(Arc::new(ApproxSurface::new(SurfaceSpec {
        description: SurfaceDescription::Blend(Arc::new(case.described().0)),
        window: ApproxWindow::of(&fit),
        fit,
    })))
}

/// **The kernel's own bands beside cones and rings read as described**, on
/// both feet, whole and in a piece. A ball's edge touches and parts, a
/// chamfer's crosses, and the row certifies. By the oracle, which reads
/// neither fit nor certificate: the edge runs within ε of the foot curve,
/// a ball's band has the support's own normal on it, near enough, and a
/// chamfer turns the way that its two feet stand. An edge that is a little
/// wrong is refused ([`little_wrong`]). *Breaks if* a kind's edge is
/// refused, or read as the other class, or the description's word is taken
/// for where the edge is.
#[test]
fn a_bands_edges_beside_cones_and_rings_read_as_described() {
    let eps = Tol::witness().eps();
    for (name, case) in parts() {
        let surface = fitted(&case, eps);
        let oracle = Oracle::of(case);
        for foot in FEET {
            let k = foot.index();
            let edge = Edge::of(surface.clone(), case.bodies[k].surface(), foot);
            let what = format!("{name}, {:?}, {foot:?}", case.form);
            // The band's outward normal beside the support's.
            let turned = |u: f64| edge.normal(u).dot(case.bodies[k].foot(edge.row.eval(u)).1);
            let outward = turned(0.0) > 0.0;
            for u in [0.0, 0.03, 0.31, 0.77] {
                let p = edge.row.eval(u);
                let (on, _) = case.bodies[k].foot(p);
                assert!(p.distance(on) <= eps, "{what}: off its support");
                let near = |t: f64| oracle.feet(t)[k].distance(p);
                // What the oracle's own numbers are out by.
                let off = near(least(near));
                assert!(
                    off <= eps + 1e-15,
                    "{what}: {off} off its foot curve at {u}"
                );
                if case.form == BlendForm::Ball {
                    let turned = turned(u) * if outward { 1.0 } else { -1.0 };
                    assert!(turned > 0.99, "{what}: {turned} at {u}");
                }
            }
            let (at, up) = case.bodies[k].foot(edge.row.eval(0.0));
            let sense = FaceSense::of_same_sense(outward);
            for span in [(0.0, 1.0), (0.2, 0.45)] {
                edge.certify(&edge.row, span)
                    .unwrap_or_else(|e| panic!("{what}, {span:?}: {e}"));
                let read = edge.wedge([sense, FaceSense::ALONG], span);
                match case.form {
                    BlendForm::Ball => assert!(
                        matches!(
                            read,
                            WedgeVerdict::Seam {
                                bend: Bend::Determinate,
                                ..
                            }
                        ),
                        "{what}, {span:?}: {read:?}"
                    ),
                    BlendForm::Chamfer => {
                        let WedgeVerdict::Crease { convexity, .. } = read else {
                            panic!("{what}, {span:?}: {read:?}")
                        };
                        // The support runs on from the foot away from the
                        // edge, and the band goes to the other foot: a
                        // valley where that is over the support's outside.
                        let over = (edge.across_the_band(0.0) - at).dot(up) > 0.0;
                        assert_eq!(convexity, turn(over), "{what}, {span:?}");
                    }
                }
            }
            little_wrong(&edge, &what);
        }
    }
}

/// A chamfer's turn where its other foot stands over the support, or under.
fn turn(over: bool) -> Convexity {
    if over {
        Convexity::Concave
    } else {
        Convexity::Convex
    }
}

/// The row of `edge` moved by fifteen tolerances is refused, and so is the
/// row of the band's other foot. Moved by a hundredth of one it certifies.
fn little_wrong(edge: &Edge, what: &str) {
    let eps = Tol::witness().eps();
    let Curve3::Nurbs(row) = &edge.row else {
        panic!("a spline")
    };
    for way in [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()] {
        for (by, certified) in [(0.01, true), (15.0, false)] {
            let moved = row.map_points(|p| p + way * (by * eps));
            let read = edge.certify(&Curve3::Nurbs(Arc::new(moved)), (0.0, 1.0));
            assert_eq!(read.is_ok(), certified, "{what}, {by}: {read:?}");
        }
    }
    let fit = edge.arena[edge.band].approx().unwrap().fit();
    let first = edge.foot == BlendFoot::First;
    let other = crate::nurbs_iso::boundary_iso_v(fit, first).unwrap();
    let read = edge.certify(&Curve3::Nurbs(Arc::new(other)), (0.0, 1.0));
    assert!(read.is_err(), "{what}: the other foot's row");
}

/// **A chamfer's edge that turns both ways is no one crease**: a ring out of a
/// wall, whose chamfer leans over the ring on one side and stands clear of it
/// on the other, so that its chord goes through the ring's tangent plane on
/// the way. The stations here agree on one side, and what is not proved is the
/// stretch between them ([`WedgeRung::Span`]). A piece with no such place in
/// it is a crease of its own turn. *Breaks if* the stations' one sign is taken
/// for the whole edge's, or the description's word that a chamfer crosses for
/// a proof that it does.
#[test]
fn a_chamfers_edge_that_turns_both_ways_is_no_one_crease() {
    let ring = Body::Ring(
        Point3::new(0.953, -0.353, -0.072),
        Vec3::new(0.587, 0.222, 0.779).normalize(),
        0.133,
        0.1,
    );
    let case = Case {
        form: BlendForm::Chamfer,
        bodies: [ring, Body::Cylinder(Point3::origin(), Vec3::unit_z(), 1.0)],
        sides: [NormalSide::Against; 2],
        length: 0.0124,
        near: Point3::new(0.8495, -0.52, 0.054),
    };
    // How the edge turns is no question of ε, and the finest fit is a slow one.
    let edge = Edge::of(fitted(&case, 1e-9), ring.surface(), BlendFoot::First);
    // How far the other foot stands over the ring, by the oracle's normal.
    let over = |u: f64| {
        let p = edge.row.eval(u);
        (edge.across_the_band(u) - p).dot(ring.foot(p).1) / case.length
    };
    let at = |k: u32| f64::from(k) / 4096.0;
    let up = (0..4096).find(|&k| over(at(k)) <= 0.0 && over(at(k + 1)) > 0.0);
    let down = (0..4096).find(|&k| over(at(k)) > 0.0 && over(at(k + 1)) <= 0.0);
    let (up, down) = (at(up.unwrap()), at(down.unwrap()));
    assert!(up < down);
    let wide = down - up;
    let wedge = |span| edge.wedge([FaceSense::ALONG; 2], span);
    for span in [
        (0.0, 1.0),
        (0.5 * up, up + 0.1 * wide),
        (up - 0.01 * wide, down + 0.01 * wide),
        (down - 0.5 * wide, 1.0),
    ] {
        let read = wedge(span);
        assert!(
            matches!(&read, WedgeVerdict::InBand(e) if e.rung() == WedgeRung::Span),
            "{span:?}: {read:?}"
        );
    }
    for span in [
        (0.2 * up, 0.8 * up),
        (up + 0.2 * wide, down - 0.2 * wide),
        (down + 0.2 * (1.0 - down), down + 0.8 * (1.0 - down)),
    ] {
        let read = wedge(span);
        let want = turn(over(span.0) > 0.0);
        assert!(
            matches!(read, WedgeVerdict::Crease { convexity, .. } if convexity == want),
            "{span:?}: {read:?}"
        );
    }
}

/// **A chamfer's edge that turns one way is proved to**, where a ring stands
/// out of a wall and out of a ball and their fits have some hundred spans.
/// The chord keeps off the ring's tangent plane all along, by the oracle's
/// normal. *Breaks if* the walk stops before each piece of the edge is short
/// enough to carry its own turn.
#[test]
fn a_chamfers_edge_that_turns_one_way_is_proved_over_many_spans() {
    let z = Vec3::unit_z();
    let cases = [
        (
            Body::Ring(
                Point3::new(0.5176, -0.6793, -0.0505),
                Vec3::new(-0.055, 0.2706, -0.9611).normalize(),
                0.4703,
                0.3208,
            ),
            Body::Cylinder(Point3::origin(), z, 1.0),
            0.0288,
            Point3::new(1.1729, -0.2444, 0.0344),
        ),
        (
            Body::Ring(
                Point3::new(-1.0022, -0.6723, -0.7337),
                Vec3::new(0.4957, -0.8352, -0.2382).normalize(),
                0.7915,
                0.3774,
            ),
            Body::Sphere(Point3::origin(), 1.0),
            0.0278,
            Point3::new(-0.567, -0.7231, 0.3499),
        ),
    ];
    for (ring, other, length, near) in cases {
        let case = Case {
            form: BlendForm::Chamfer,
            bodies: [ring, other],
            sides: [NormalSide::Along; 2],
            length,
            near,
        };
        // How the edge turns is no question of ε.
        let edge = Edge::of(fitted(&case, 1e-6), ring.surface(), BlendFoot::First);
        let over = |u: f64| {
            let p = edge.row.eval(u);
            (edge.across_the_band(u) - p).dot(ring.foot(p).1) / length
        };
        let least = (0..=4096).map(|k| over(f64::from(k) / 4096.0));
        let least = least.reduce(f64::min).unwrap();
        assert!(least > 0.05, "{least}");
        let outward = edge.normal(0.0).dot(ring.foot(edge.row.eval(0.0)).1) > 0.0;
        let senses = [FaceSense::of_same_sense(outward), FaceSense::ALONG];
        let read = edge.wedge(senses, (0.0, 1.0));
        assert!(
            matches!(read, WedgeVerdict::Crease { convexity, .. } if convexity == turn(true)),
            "{read:?}"
        );
    }
}

/// The round of radius 1 that a ball sweeps along a ruling of a cone,
/// inside it: a straight run, whose ruling stands `from` off the cone's
/// axis where it begins and `to` where it ends, `run` on.
fn in_a_cone(from: f64, to: f64, run: f64) -> Edge {
    let sin = (to - from) / run;
    let slope = ConeSlope::fixture(sin.abs() / (1.0 - sin * sin).sqrt());
    // The ruling is `x = 1`, `z = 0`, with the ball above it. The axis is
    // `from` off it where it begins, square to itself.
    let cos = (1.0 - sin * sin).sqrt();
    let widens = sin.signum();
    let axis = Vec3::new(0.0, widens * cos, sin.abs());
    let square = Vec3::new(0.0, -widens * sin.abs(), cos);
    let held = Point3::new(1.0, 0.0, 0.0) + square * from;
    let frame = Frame::new(held, axis, Vec3::unit_x());
    let radius = Radius::fixture(from, Tol::witness());
    let cone = Surface::Cone(Cone::at_circle(frame, radius, slope));
    let wall = Surface::Plane {
        frame: Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_y()),
    };
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let fit = NurbsSurface::new(
        KnotVector::bezier(1, (0.0, 1.0)).unwrap(),
        KnotVector::bezier(2, (0.0, 1.0)).unwrap(),
        [0.0, run]
            .into_iter()
            .flat_map(|y| [(1.0, 0.0), (0.0, 0.0), (0.0, 1.0)].map(|(x, z)| Point3::new(x, y, z)))
            .collect(),
        [1.0, w, 1.0].repeat(2),
    )
    .unwrap();
    let support = |surface, side| geom::BlendSupport { surface, side };
    let described = geom::BlendDescription {
        form: BlendForm::Ball,
        supports: [
            support(cone.clone(), NormalSide::Against),
            support(wall, NormalSide::Along),
        ],
        length: 1.0,
        witness: Point3::new(1.0, 1.0, 1.0),
    };
    let band = Surface::Approx(Arc::new(ApproxSurface::new(SurfaceSpec {
        description: SurfaceDescription::Blend(Arc::new(described)),
        window: ApproxWindow::of(&fit),
        fit,
    })));
    Edge::of(band, cone, BlendFoot::First)
}

/// **A cone's bend is read where the edge comes nearest its axis, and not
/// where it begins**: a ball of radius 1 along a ruling that begins with
/// room round it and ends with none, and one that goes the other way.
/// Neither is shown to part from the wall, so with the materials opposed
/// neither is a slit. One with room all along parts and is. *Breaks if* the
/// bend is read at a station, or the cone's own angle is left out of it.
#[test]
fn the_bend_inside_a_cone_is_bounded_over_the_whole_edge() {
    for (from, to, parts) in [
        (2.0, 1.2, true),
        (1.2, 2.0, true),
        (2.0, 0.7, false),
        (0.7, 2.0, false),
        // Nearer the axis than the ball is large, and square to the wall
        // the cone still has room: its radius of curvature is 1.09.
        (1.9, 0.9, true),
    ] {
        let edge = in_a_cone(from, to, 2.0);
        let cone = &edge.arena[edge.across];
        for t in [0.0, 0.5, 1.0] {
            let p = edge.row.eval(t);
            assert!(
                crate::implicit_residual(cone, p).abs() < 1e-12,
                "{from} {to}"
            );
        }
        // The cone's outward normal is down at the ruling, the band's up or
        // down by its chart.
        let sense = FaceSense::of_same_sense(edge.normal(0.0).z < 0.0);
        let span = (0.0, 1.0);
        let seam = edge.wedge([sense, FaceSense::ALONG], span);
        let bend = if parts {
            Bend::Determinate
        } else {
            Bend::UnderDetermined
        };
        assert!(
            matches!(seam, WedgeVerdict::Seam { bend: b, .. } if b == bend),
            "{from} to {to}: {seam:?}"
        );
        let opposed = edge.wedge(
            [
                FaceSense::of_same_sense(!sense.same_sense()),
                FaceSense::ALONG,
            ],
            span,
        );
        if parts {
            assert!(matches!(opposed, WedgeVerdict::End { .. }), "{opposed:?}");
        } else {
            assert!(
                matches!(&opposed, WedgeVerdict::InBand(e) if e.rung() == WedgeRung::End),
                "{from} to {to}: {opposed:?}"
            );
        }
    }
}

/// **A contact that has no room is not shown to part by an edge within ε of
/// it that has**: a ball of radius 1 along 20 of a ruling, to where the
/// cone's own radius of curvature is 1, on a body ten times as large. The
/// edge that is held ends one ε farther out. One a hundredth farther out
/// parts. *Breaks if* the bend is decided at a lever longer than the edge
/// is from the axis, at which ε moves the margin past the band.
#[test]
fn a_bend_within_the_tolerance_of_none_is_not_shown_to_part() {
    let far = ReachBounds::exact(geom_core::test_support::fixture_lever(10.0));
    let (run, sin) = (20.0, 0.999_f64);
    let end = (1.0 - sin * sin).sqrt();
    for (off, parts) in [(Tol::witness().eps(), false), (1e-2, true)] {
        let edge = in_a_cone(end + off + sin * run, end + off, run);
        let sense = FaceSense::of_same_sense(edge.normal(0.0).z < 0.0);
        let walk = edge.walk([sense, FaceSense::ALONG], (0.0, 1.0));
        let read = edge_wedge_over(&walk, far, band());
        let bend = if parts {
            Bend::Determinate
        } else {
            Bend::UnderDetermined
        };
        assert!(
            matches!(read, WedgeVerdict::Seam { bend: b, .. } if b == bend),
            "{off}: {read:?}"
        );
    }
}

/// **A ring's bend toward a ball outside it is its own at the place of the
/// edge nearest its axis**: along a circle round the axis it is the second
/// derivative of the distance there, by differences of the oracle's, none
/// on the ring's outer half; along a tilted one it is no less than that at
/// any place. *Breaks if* the ring's bend is read as its tube's, or by its
/// outer radius, or a ball wider than its hole is said to have room there.
#[test]
fn a_rings_outward_bend_is_bounded_over_the_whole_edge() {
    let (z, o) = (Vec3::unit_z(), Point3::origin());
    for (major, minor) in [(1.0, 0.95), (1.0, 0.7), (6.0, 1.0)] {
        let body = Body::Ring(o, z, major, minor);
        let ring = body.surface();
        let on = |tube: f64, turn: f64| {
            let off = major + minor * tube.cos();
            Point3::new(off * turn.cos(), off * turn.sin(), minor * tube.sin())
        };
        // How sharply the ring bends away from its inside, round its axis.
        let bends = |p: Point3<f64>| {
            let round = z.cross(p - o).normalize();
            let h = 1e-3 * (major - minor);
            let there = |s: f64| body.distance(p + round * s);
            let k = (there(h) + there(-h) - 2.0 * there(0.0)) / (h * h);
            (-k).max(0.0)
        };
        let bend = |carrier: &Curve3<f64>| {
            let p = carrier.eval(0.0);
            let run = (carrier, (0.0, 1.0));
            Toward::along(&ring, NormalSide::Along, run, p, band())
                .unwrap()
                .bend
        };
        let through = |tube: &dyn Fn(f64) -> f64| {
            let points: Vec<_> = (0..64)
                .map(|k| std::f64::consts::TAU * f64::from(k) / 64.0)
                .map(|t| on(tube(t), t))
                .collect();
            let closed = geom::curves::PeriodicNurbs3::interpolate(&points).unwrap();
            Curve3::Nurbs(Arc::new(closed.whole_loop().clone()))
        };
        for tube in [0.0, 1.0, 1.7, 2.4, std::f64::consts::PI] {
            let (told, own) = (bend(&through(&|_| tube)), bends(on(tube, 0.0)));
            assert!(
                told >= own * (1.0 - 1e-4) && told <= 1.05 * own + 0.02 / minor,
                "{major} {minor}, {tube}: {told} against {own}"
            );
        }
        let tilted = |t: f64| 1.6 + 1.2 * t.cos();
        let told = bend(&through(&tilted));
        for k in 0..64 {
            let t = std::f64::consts::TAU * f64::from(k) / 64.0;
            let own = bends(on(tilted(t), t));
            assert!(told >= own * (1.0 - 1e-4), "{major} {minor}: {told}, {own}");
        }
    }
}

/// How a ball of radius `length` on `side` of `support` touches it along
/// `carrier`, the materials aligned or opposed. The other face is the support
/// again: a touch asks of the band only its normals.
fn touched(
    support: &Surface<f64>,
    (side, length): (NormalSide, f64),
    carrier: &Curve3<f64>,
    aligned: bool,
) -> WedgeVerdict {
    let face = |sense| SideFace {
        surface: support,
        sense,
    };
    let other = FaceSense::of_same_sense(aligned);
    let walk = WedgeWalk::along_edge(face(FaceSense::ALONG), face(other), carrier, 0.0, 1.0);
    let station = crate::dihedral::Station::on(carrier, 0.0);
    let stations = [(0, station, [crate::dihedral::FaceJet::Implicit(support); 2])];
    let described = DescribedContact {
        row: in_a_cone(2.0, 1.2, 2.0).band_row(),
        form: BlendForm::Ball,
        side,
        length,
        support: 0,
    };
    described.touch(&walk, &stations, reach_of(1.0), band())
}

/// The reach of a body about `size` long.
fn reach_of(size: f64) -> ReachBounds<'static, f64> {
    ReachBounds::exact(geom_core::test_support::fixture_lever(size))
}

/// **A contact beside a ring that has no room is not shown to part by an
/// edge within ε of it that has**, as inside a cone: the ball just fills the
/// bend of the ring at a fifth over its hole, and the edge runs one ε farther
/// out. One a hundredth farther out parts. *Breaks if* the bend is decided at
/// the tube's radius, sixteen times as long as the edge is from the axis.
#[test]
fn a_bend_beside_a_ring_within_the_tolerance_of_none_is_not_shown_to_part() {
    let (major, minor) = (1.0, 0.95);
    let ring = Body::Ring(Point3::origin(), Vec3::unit_z(), major, minor).surface();
    let off = 1.2 * (major - minor);
    let ball = off * minor / (major - off);
    for (by, parts) in [(Tol::witness().eps(), false), (1e-2, true)] {
        let start = Point3::new(off + by, 0.0, 0.0);
        let line = Curve3::line(start, geom_core::UnitVec3::exact_y());
        let read = touched(&ring, (NormalSide::Along, ball), &line, true);
        let bend = if parts {
            Bend::Determinate
        } else {
            Bend::UnderDetermined
        };
        assert!(
            matches!(read, WedgeVerdict::Seam { bend: b, .. } if b == bend),
            "{by}: {read:?}"
        );
    }
}

/// **A bound on the edge that reaches a cone's axis shows no parting, and
/// takes no join away**: most of a turn round the cone in one span, whose
/// control points stand round the axis. Aligned, the faces join smoothly.
/// Opposed, no end is decided. *Breaks if* a bend over no distance is read as
/// a bound that has no number.
#[test]
fn a_bound_that_reaches_the_axis_leaves_a_smooth_join_standing() {
    let edge = in_a_cone(2.0, 1.2, 2.0);
    let cone = &edge.arena[edge.across];
    let Surface::Cone(held) = cone else {
        panic!("a cone")
    };
    let (o, z) = (held.held_point(), held.axis());
    let x = Vec3::unit_x();
    let y = z.cross(x);
    let turn = 260.0_f64.to_radians();
    let handle = 4.0 / 3.0 * (turn / 4.0).tan();
    let control = [(0.0, 0.0), (0.0, handle), (turn, -handle), (turn, 0.0)].map(|(t, along)| {
        let (s, c) = f64::sin_cos(t);
        o + (x * (c - along * s) + y * (s + along * c)) * 2.0
    });
    let row = geom::NurbsCurve3::new(
        KnotVector::bezier(3, (0.0, 1.0)).unwrap(),
        control.to_vec(),
        vec![1.0; 4],
    );
    let row = Curve3::Nurbs(Arc::new(row.unwrap()));
    let near = |t: f64| (row.eval(t) - o).cross(z).norm();
    assert!((0..=100).all(|k| near(f64::from(k) / 100.0) > 1.9));
    let ball = (NormalSide::Against, 1.0);
    let joined = touched(cone, ball, &row, true);
    assert!(
        matches!(
            joined,
            WedgeVerdict::Seam {
                bend: Bend::UnderDetermined,
                ..
            }
        ),
        "{joined:?}"
    );
    let folded = touched(cone, ball, &row, false);
    assert!(
        matches!(&folded, WedgeVerdict::InBand(e) if e.rung() == WedgeRung::End),
        "{folded:?}"
    );
}
