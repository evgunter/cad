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

use super::DescribedContact;
use crate::blend_fit::kinds::{Case, Oracle, parts};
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

/// The band of `case` as the kernel fits it, at the run's tolerance.
fn fitted(case: &Case) -> Surface<f64> {
    let (fit, _) = case.fitted(Tol::witness().eps()).unwrap();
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
/// the ball's band is square to the support's own normal nowhere on it, and
/// a chamfer turns the way that its two feet stand. *Breaks if* a kind's
/// edge is refused, or read as the other class.
#[test]
fn a_bands_edges_beside_cones_and_rings_read_as_described() {
    let eps = Tol::witness().eps();
    for (name, case) in parts() {
        let surface = fitted(&case);
        let oracle = Oracle::of(case);
        for foot in FEET {
            let k = foot.index();
            let edge = Edge::of(surface.clone(), case.bodies[k].surface(), foot);
            let what = format!("{name}, {:?}, {foot:?}", case.form);
            for u in [0.03, 0.31, 0.77] {
                let p = edge.row.eval(u);
                let (on, _) = case.bodies[k].foot(p);
                assert!(p.distance(on) <= eps, "{what}: off its support");
                let near = |t: f64| oracle.feet(t)[k].distance(p);
                let t = (0..4000)
                    .map(|i| f64::from(i) / 4000.0)
                    .min_by(|a, b| near(*a).total_cmp(&near(*b)))
                    .unwrap();
                assert!(near(t) < 0.05 * case.length, "{what}: off its foot curve");
            }
            // The band's outward normal beside the support's.
            let (at, up) = case.bodies[k].foot(edge.row.eval(0.0));
            let turned = edge.normal(0.0).dot(up);
            let sense = FaceSense::of_same_sense(turned > 0.0);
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
                        let other = edge.arena[edge.band].approx().unwrap().fit();
                        #[allow(clippy::cast_precision_loss)]
                        let over = (other.eval(0.0, 1.0 - k as f64) - at).dot(up) > 0.0;
                        let want = if over {
                            Convexity::Concave
                        } else {
                            Convexity::Convex
                        };
                        assert_eq!(convexity, want, "{what}, {span:?}");
                    }
                }
            }
        }
    }
}

/// **An edge that is a little wrong is refused**: the row moved by ten
/// tolerances, and the row of the band's other foot. One moved by a
/// hundredth of one certifies. *Breaks if* the description's word is taken
/// for where the edge is.
#[test]
fn an_edge_a_little_off_its_row_is_refused_beside_a_cone_and_a_ring() {
    let eps = Tol::witness().eps();
    for (name, case) in parts() {
        let surface = fitted(&case);
        for foot in FEET {
            let edge = Edge::of(surface.clone(), case.bodies[foot.index()].surface(), foot);
            let Curve3::Nurbs(row) = &edge.row else {
                panic!("a spline")
            };
            for way in [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()] {
                for (by, certified) in [(0.01, true), (15.0, false)] {
                    let moved = row.map_points(|p| p + way * (by * eps));
                    let read = edge.certify(&Curve3::Nurbs(Arc::new(moved)), (0.0, 1.0));
                    assert_eq!(read.is_ok(), certified, "{name}, {foot:?}, {by}: {read:?}");
                }
            }
            let fit = edge.arena[edge.band].approx().unwrap().fit();
            let other = crate::nurbs_iso::boundary_iso_v(fit, foot == BlendFoot::First).unwrap();
            let read = edge.certify(&Curve3::Nurbs(Arc::new(other)), (0.0, 1.0));
            assert!(read.is_err(), "{name}, {foot:?}: the other foot's row");
        }
    }
}

/// How far the run of [`in_a_cone`] goes along the ruling.
const RUN: f64 = 2.0;

/// The round of radius 1 that a ball sweeps along a ruling of a cone,
/// inside it: a straight run, whose ruling stands `from` off the cone's
/// axis where it begins and `to` where it ends.
fn in_a_cone(from: f64, to: f64) -> Edge {
    let sin = (to - from) / RUN;
    let slope = ConeSlope::fixture((sin.abs() / (1.0 - sin * sin).sqrt()).abs());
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
        [0.0, RUN]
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
        let edge = in_a_cone(from, to);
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

mod rev_m;
