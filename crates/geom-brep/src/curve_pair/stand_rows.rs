//! **A leg read across the plane of an edge off its torus**
//! ([`super::on_surface::OnSurface::meet`], "An edge off its surface"):
//! how far the edge is bounded to stand, and what the meeting's reach
//! holds, against the edge's own crossing of the leg.
//!
//! The truth is the edge's foot on the torus, read in the torus's chart:
//! a parallel leg at the minor angle `v` meets it where the edge's own
//! point has that minor angle, a meridian leg where it has the leg's
//! azimuth. Either is the root of a function of the edge's parameter
//! alone, bisected.

#![allow(clippy::unwrap_used, clippy::panic)]

use super::on_surface::{
    Charted, MeetSide, MeetingReach, Met, OnEdge, OnSurface, Shape, SurfaceCurve,
};
use crate::SurfaceKey;
use core::f64::consts::{PI, TAU};
use geom::Curve3;
use geom_core::{Band, Interval, Point2, Point3, Vec3};
use test_utils::fuzz;

/// What these rows' side readings are decided under.
const ROW: geom_core::test_support::StandIn = geom_core::test_support::StandIn::Reading;
const BIG: f64 = 2.0;
const SMALL: f64 = 0.5;
/// How far each edge's own torus is moved, turned or resized.
const STAND: f64 = 0.9e-9;
/// More than rounding moves a root by, where the leg crosses the plane at
/// the least sine the rows ask at.
const ROUNDING: f64 = 1e-10;

fn band(top: f64) -> Band {
    Band::new(top / 2.0, top).unwrap()
}

fn key() -> SurfaceKey {
    slotmap::SlotMap::<SurfaceKey, ()>::with_key().insert(())
}

fn size(x: f64) -> geom_core::Size<f64> {
    geom_core::Size::fixture(x)
}

/// A torus's place and radii: about `origin`, its axis turned by `tilt`
/// from `z` toward `x`.
#[derive(Clone, Copy, Debug)]
struct Own {
    origin: Vec3<f64>,
    tilt: f64,
    big: f64,
    small: f64,
}

/// The legs' torus.
const FACE: Own = Own {
    origin: Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    },
    tilt: 0.0,
    big: BIG,
    small: SMALL,
};

impl Own {
    fn along(&self, v: Vec3<f64>) -> Vec3<f64> {
        let (s, c) = self.tilt.sin_cos();
        Vec3::new(c * v.x + s * v.z, v.y, c * v.z - s * v.x)
    }

    fn at(&self, v: Vec3<f64>) -> Point3<f64> {
        Point3::origin() + self.origin + self.along(v)
    }

    fn frame(&self) -> geom::Frame<f64> {
        geom::Frame::new(
            self.at(Vec3::zero()),
            self.along(Vec3::new(0.0, 0.0, 1.0)),
            self.along(Vec3::new(1.0, 0.0, 0.0)),
        )
    }

    fn ring(&self) -> geom::RingTorus<f64> {
        geom::RingTorus::fixture(self.big, self.small, geom_core::Tol::witness())
    }

    fn surface(&self) -> geom::Surface<f64> {
        geom::Surface::Torus {
            frame: self.frame(),
            ring: self.ring(),
        }
    }

    /// The Villarceau circle's centre, axis and seam.
    fn villarceau(&self) -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
        let sin = self.small / self.big;
        let cos = (1.0 - sin.powi(2)).sqrt();
        (
            self.at(Vec3::new(0.0, self.small, 0.0)),
            self.along(Vec3::new(-sin, 0.0, cos)),
            self.along(Vec3::new(cos, 0.0, sin)),
        )
    }

    fn circle(&self) -> Curve3<f64> {
        let (centre, axis, seam) = self.villarceau();
        Curve3::circle(centre, axis, size(self.big), seam)
    }

    /// The ellipse `by` off the Villarceau circle either way.
    fn ellipse(&self, by: f64) -> Curve3<f64> {
        let (centre, axis, seam) = self.villarceau();
        Curve3::ellipse(centre, axis, size(self.big + by), size(self.big - by), seam).unwrap()
    }

    fn oval(&self, offset: f64) -> Curve3<f64> {
        let f = self.frame();
        let mint = band(1e-11);
        Curve3::spiric(f.origin(), f.axis(), f.u_ref(), self.ring(), offset, mint).unwrap()
    }
}

/// `FACE`, and `FACE` moved by `STAND` either way in each of its places
/// and radii, a turn at the arm of its outer equator.
fn poses() -> Vec<(String, Own)> {
    let mut out = vec![("exact".to_owned(), FACE)];
    for s in [STAND, -STAND] {
        let shift = |x, y, z| Own {
            origin: Vec3::new(x, y, z) * s,
            ..FACE
        };
        out.extend(
            [
                (
                    "tube",
                    Own {
                        small: SMALL + s,
                        ..FACE
                    },
                ),
                (
                    "major",
                    Own {
                        big: BIG + s,
                        ..FACE
                    },
                ),
                ("along x", shift(1.0, 0.0, 0.0)),
                ("along y", shift(0.0, 1.0, 0.0)),
                ("along z", shift(0.0, 0.0, 1.0)),
                (
                    "tilt",
                    Own {
                        tilt: s / (BIG + SMALL),
                        ..FACE
                    },
                ),
            ]
            .map(|(name, own)| (format!("{name} by {s:e}"), own)),
        );
    }
    out
}

/// A leg of `FACE`: its parallel at a minor angle, or its meridian at an
/// azimuth.
#[derive(Clone, Copy, Debug)]
enum Leg {
    Parallel(f64),
    Meridian(f64),
}

impl Leg {
    fn on<T: geom_core::Decide>(self, on: &Charted<T>) -> SurfaceCurve<T> {
        let i = T::from_f64;
        match self {
            Self::Parallel(v) => SurfaceCurve::parallel(on, Point2::new(i(0.3), i(v)), true),
            Self::Meridian(u) => SurfaceCurve::meridian(on, Point2::new(i(u), i(0.3)), true),
        }
        .unwrap()
    }

    /// How far round the tube, or the axis, the foot of `p` is from the
    /// leg.
    fn gap(self, p: Point3<f64>) -> f64 {
        let d = match self {
            Self::Parallel(v) => p.z.atan2(p.x.hypot(p.y) - BIG) - v,
            Self::Meridian(u) => p.y.atan2(p.x) - u,
        };
        d - TAU * (d / TAU).round()
    }

    /// Where the foot of `edge`, over a whole turn, crosses the leg: its
    /// parameters, one per sign change of a scan, two where a dip of the
    /// scan reaches across, each bisected.
    fn crossings(self, edge: &Curve3<f64>) -> Vec<f64> {
        let gap = |t: f64| self.gap(edge.eval(t));
        let n = 720;
        let at = |i: i32| f64::from(i) * TAU / f64::from(n) - PI + 1e-5;
        let root = |mut lo: f64, mut hi: f64| {
            let below = gap(lo) < 0.0;
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                if (gap(mid) < 0.0) == below {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            0.5 * (lo + hi)
        };
        let mut out = Vec::new();
        for i in 0..n {
            let (lo, hi) = (at(i), at(i + 1));
            let (a, b) = (gap(lo), gap(hi));
            if a.abs() > 1.0 {
                continue;
            }
            if (a < 0.0) != (b < 0.0) {
                out.push(root(lo, hi));
                continue;
            }
            // The nearest the foot comes to the leg over this step and the
            // one before it, by thirds.
            let before = gap(at(i - 1));
            if (before < 0.0) != (a < 0.0) || a.abs() > before.abs() || a.abs() > b.abs() {
                continue;
            }
            let (mut near, mut far) = (at(i - 1), hi);
            for _ in 0..80 {
                let third = (far - near) / 3.0;
                let (p, q) = (near + third, far - third);
                let side = a.signum();
                if side * gap(p) < side * gap(q) {
                    far = q;
                } else {
                    near = p;
                }
            }
            if (gap(near) < 0.0) != (a < 0.0) {
                out.extend([root(at(i - 1), near), root(near, hi)]);
            }
        }
        out
    }

    /// How far the leg's nearer extreme stands past `edge`'s plane:
    /// negative where the leg misses it.
    fn depth(self, edge: &Curve3<f64>) -> f64 {
        let plane = OnSurface::edge(key(), edge, (-PI, PI)).plane().unwrap();
        let Shape::Circle(leg) = self.on(&Charted::record(key(), &FACE.surface())).shape() else {
            unreachable!("a torus's legs are circles")
        };
        let (lo, hi) = geom::Conic::height_along(&leg, plane.origin(), plane.axis()).extremes();
        hi.min(-lo)
    }

    /// The leg of `self`'s family between it and `other` whose depth is
    /// `depth`, `self` shallower than that and `other` deeper.
    fn at_depth(self, other: f64, edge: &Curve3<f64>, depth: f64) -> Self {
        let (at, mut lo): (fn(f64) -> Self, f64) = match self {
            Self::Parallel(v) => (Self::Parallel, v),
            Self::Meridian(u) => (Self::Meridian, u),
        };
        let mut hi = other;
        assert!(at(lo).depth(edge) < depth && depth < at(hi).depth(edge));
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if at(mid).depth(edge) < depth {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        at(hi)
    }
}

/// How far `edge` is bounded to stand off `FACE`.
fn stand(edge: &Curve3<f64>) -> f64 {
    let leg = Leg::Parallel(0.4).on(&Charted::record(key(), &FACE.surface()));
    let on = OnSurface::edge(key(), edge, (-PI, PI));
    on.off_surface(&leg).unwrap()
}

/// `edge`'s meetings with `leg`, each a corner of its point's box, its
/// parameter on the edge and how far along the leg it reaches, with the
/// box's width; `None` where the reading refuses. `ends` reads a value's
/// least and greatest.
fn met<T: crate::ScalarLanes>(
    edge: &Curve3<T>,
    leg: Leg,
    on: &geom::Surface<T>,
    band: Band,
    ends: fn(T::Value) -> (f64, f64),
) -> Option<Vec<(Point3<f64>, f64, f64)>> {
    let leg = leg.on(&Charted::record(key(), on));
    // The whole turn, its ends off where the rows' legs cross: an oval's
    // at the outer equator.
    let start = match edge {
        Curve3::Spiric { .. } => T::zero(),
        _ => -T::pi(),
    };
    let span = (start, start + T::tau());
    let whole = || ((T::zero(), T::tau()), true);
    let Ok(Met::Meets(met)) = OnSurface::edge(key(), edge, span).meet(&leg, whole, ROW, band)
    else {
        return None;
    };
    let hi = |x| ends(x).1;
    met.iter()
        .map(|m| {
            let (y, Some(MeetingReach::Arc(reach))) = m.at.into_parts() else {
                panic!("a leg's crossing reaches along the leg")
            };
            let OnEdge::Inside { t } = m.on_edge else {
                return None;
            };
            let width = (y.map(hi) - y.map(|c| ends(c).0)).norm();
            matches!(m.side, MeetSide::Own).then(|| (y.map(hi), hi(t), hi(reach) + width))
        })
        .collect()
}

/// `met`'s `ends` at each scalar.
fn alone(x: f64) -> (f64, f64) {
    (x, x)
}
fn enclosed(x: Interval) -> (f64, f64) {
    use geom_core::test_support::RawEnds as _;
    (x.lo(), x.hi())
}

/// The sine at which `leg` crosses `edge` from one side of it to the
/// other, read at `y` and the edge's parameter `t`.
fn crossing(edge: &Curve3<f64>, leg: Leg, y: Point3<f64>, t: f64) -> f64 {
    let face = FACE.surface();
    let Shape::Circle(circle) = leg.on(&Charted::record(key(), &face)).shape() else {
        unreachable!("a torus's legs are circles")
    };
    let centre = geom::Conic::point_at(&circle, 0.0).mid(geom::Conic::point_at(&circle, PI));
    let heading = circle.axis().cross(y - centre).normalize();
    let (_, _, normal) = crate::curve_face::carrier_distance::distance(&face, y).unwrap();
    heading.dot(normal.cross(edge.deriv(t).normalize()))
}

/// **Every meeting's reach holds the edge's own crossing, none is missed,
/// and each is crossed the way its reading says**: legs of the torus
/// `(2, 0.5)` against a Villarceau circle, the ellipse `STAND` off that
/// circle either way, a spiric oval by the inner equator, and one a pair
/// of stands from the figure-eight, each edge
/// on its torus and on one moved, turned and resized by `STAND`. The
/// parallels run all round the tube, and `1e-3` to `1e-9` from where one
/// touches the circle's plane; the meridians cross the oval deep, and
/// where their nearer extreme over its plane stands past the edge's stand
/// by a hundredth of that and more; both run down to the figure-eight's
/// node. A reading that answers has as many
/// meetings as the edge has crossings, and only the legs by a touch or the
/// node may be refused. The sine at a root is `1/√2` of the sine at the
/// edge's own crossing or more, of one sign. At `f64` and at `Interval`.
///
/// Mutants: the reach as the stand without the angle; as none; its depth
/// not lessened by the stand; an ellipse read as the whole of its plane's
/// section.
#[test]
fn a_meetings_reach_holds_the_edges_own_crossing() {
    let offset = 1.49;
    let face = FACE.surface();
    let twin: geom::Surface<Interval> = face.fixture_at(geom_core::lift::Embed);
    // The Villarceau circle's plane, through the centre at the sine
    // `r/R`, touches the parallel at the tube angle with
    // `ρ·sin = r·|sin v|·cos`.
    let touch = (-SMALL / BIG).acos();
    for (pose, own) in poses() {
        for (name, edge) in [
            ("circle", own.circle()),
            ("wide ellipse", own.ellipse(STAND)),
            ("tall ellipse", own.ellipse(-STAND)),
            ("spiric", own.oval(offset)),
            ("neck", own.oval(BIG - SMALL - 2.0 * STAND)),
        ] {
            let lifted = edge.fixture_at(geom_core::lift::Embed);
            let (wide, narrow) = (band(1e-9), band(1e-11));
            let mut legs: Vec<(Leg, Band, bool)> = (0..12)
                .map(|i| 0.07 - PI + f64::from(i) * TAU / 12.0)
                .map(|v| (Leg::Parallel(v), wide, true))
                .collect();
            if name == "spiric" {
                legs.extend([0.2, 0.7, 1.2].map(|u| (Leg::Meridian(u), wide, true)));
                let least = Leg::Meridian((offset / (BIG - SMALL)).acos() - 1e-6);
                let off = stand(&edge);
                for past in [1.5e-11, 1e-10, 1e-9, 1e-8, 1e-6] {
                    let leg = least.at_depth(0.2, &edge, off + past);
                    legs.push((leg, narrow, true));
                }
            } else if name == "neck" {
                for d in [0.1, 1e-2, 1e-3, 1e-4, 6e-5, 3e-5, 1e-5, 1e-9] {
                    for leg in [
                        Leg::Parallel(PI - d),
                        Leg::Parallel(PI + d),
                        Leg::Meridian(d),
                    ] {
                        legs.push((leg, wide, d >= 1e-2));
                    }
                }
            } else {
                for d in [1e-3, 1e-4, 1e-5, 1e-6, 1e-9] {
                    for v in [touch - d, touch + d, -touch - d, -touch + d] {
                        legs.push((Leg::Parallel(v), wide, false));
                    }
                }
            }
            for (leg, band, answers) in legs {
                let truth = leg.crossings(&edge);
                for (scalar, met) in [
                    ("f64", met(&edge, leg, &face, band, alone)),
                    ("Interval", met(&lifted, leg, &twin, band, enclosed)),
                ] {
                    let what = format!("{name}, {pose}, {scalar}, {leg:?}");
                    let Some(met) = met else {
                        assert!(!answers, "{what}: refused");
                        continue;
                    };
                    assert_eq!(met.len(), truth.len(), "{what}: {met:?}, {truth:?}");
                    for &t in &truth {
                        let x = edge.eval(t);
                        let far = |y: Point3<f64>| (y - x).norm();
                        let &(y, read, reach) = met
                            .iter()
                            .min_by(|a, b| far(a.0).total_cmp(&far(b.0)))
                            .unwrap();
                        assert!(
                            far(y) <= reach + stand(&edge) + ROUNDING,
                            "{what}: {x:?} past the reach {reach:e} of {y:?}"
                        );
                        let (got, want) =
                            (crossing(&edge, leg, y, read), crossing(&edge, leg, x, t));
                        assert!(
                            got * want.signum() > 0.7 * want.abs(),
                            "{what}: {got:e} at {y:?}, {want:e} at {x:?}"
                        );
                    }
                }
            }
        }
    }
}

/// **An edge's bound on how far it stands off its torus or spindle sheet
/// is at least its farthest point's distance, and rounding where it lies
/// on it**: parallels, meridians, Villarceau circles, ellipses about them
/// and spiric ovals, moved, turned and resized together by up to a tenth
/// of the tube, off rings and sheets of any place and pose. A sheet's
/// bound is to the whole spindle, whose tube circles run on past the
/// apexes. A counterexample search: the seed varies.
///
/// Mutant: any one term of the bound dropped.
#[test]
fn an_edges_stand_bounds_its_farthest_point() {
    let mut rng = fuzz::start("stand_bounds");
    let any = |rng: &mut fuzz::Rng| {
        Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        )
    };
    let unit = |rng: &mut fuzz::Rng| loop {
        let v = any(rng);
        if v.norm() > 0.2 && v.norm() < 1.0 {
            break v.normalize();
        }
    };
    for i in 0..fuzz::scaled(600) {
        let (axis, ring) = (unit(&mut rng), rng.below(3) > 0);
        let square = |rng: &mut fuzz::Rng, n: Vec3<f64>| n.cross(unit(rng)).normalize();
        let seam = square(&mut rng, axis);
        let origin = Point3::origin() + any(&mut rng) * [0.0, 1.0, 100.0][rng.below(3)];
        let frame = geom::Frame::new(origin, axis, seam);
        let small = rng.log_uniform(0.1, 10.0);
        let big = small
            * if ring {
                rng.range(1.01, 9.0)
            } else {
                rng.range(0.05, 0.95) * [1.0, -1.0][rng.below(2)]
            };
        let tol = geom_core::Tol::witness();
        let surface = if ring {
            geom::Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(big, small, tol),
            }
        } else {
            geom::Surface::Spindle {
                frame,
                sheet: geom::SpindleSheet::fixture(big, small, tol),
            }
        };
        let moved = [0.0, 1e-12, 1e-9, 1e-6, 1e-3, 0.1][rng.below(6)] * small;
        let (u, v) = (rng.range(-PI, PI), rng.range(-1.0, 1.0));
        let radial = frame.radial(u).get();
        let kind = rng.below(if ring { 4 } else { 2 });
        let edge = if kind == 3 {
            // The oval's own torus, moved off the surface.
            let turned = (axis + any(&mut rng) * (moved / big)).normalize();
            let own = geom::RingTorus::fixture(
                big + rng.range(0.0, 1.0) * moved,
                small - rng.range(0.0, 0.1) * moved,
                tol,
            );
            let mint = Band::new(1e-9, 1e-8).unwrap();
            let offset = rng.range(0.05, 0.99) * (big - small);
            Curve3::spiric(
                origin + any(&mut rng) * moved,
                turned,
                square(&mut rng, turned),
                own,
                offset,
                mint,
            )
            .unwrap()
        } else {
            let (centre, normal, radius) = match kind {
                0 => (
                    origin + axis * (small * v.sin()),
                    axis,
                    big + small * v.cos(),
                ),
                1 => (origin + radial * big, radial.cross(axis), small),
                _ => {
                    let sin = small / big;
                    let lean = axis * (1.0 - sin.powi(2)).sqrt() + axis.cross(radial) * sin;
                    (origin + radial * small, lean, big)
                }
            };
            if radius < 0.2 * small {
                continue;
            }
            let normal = (normal + any(&mut rng) * (moved / radius)).normalize();
            let (a, b) = (rng.range(-1.0, 1.0) * moved, rng.range(-1.0, 1.0) * moved);
            let centre = centre + any(&mut rng) * moved;
            let seam = square(&mut rng, normal);
            if rng.below(2) == 0 {
                Curve3::circle(centre, normal, size(radius + a), seam)
            } else {
                Curve3::ellipse(centre, normal, size(radius + a), size(radius + b), seam).unwrap()
            }
        };
        let leg = Leg::Meridian(0.3).on(&Charted::record(key(), &surface));
        let bound = OnSurface::edge(key(), &edge, (-PI, PI))
            .off_surface(&leg)
            .unwrap();
        // The nearest of the tube circle about the major radius and its
        // mirror across the axis.
        let off = |p: Point3<f64>| {
            let w = p - origin;
            let (h, rho) = (w.dot(axis), w.cross(axis).norm());
            [big, -big]
                .map(|r| ((rho - r).hypot(h) - small).abs())
                .into_iter()
                .fold(f64::INFINITY, f64::min)
        };
        let farthest = (0..90)
            .map(|k| off(edge.eval(f64::from(k) * TAU / 90.0)))
            .fold(0.0, f64::max);
        let rounding = 1e-14 * (big.abs() + small + (origin - Point3::origin()).norm());
        let what = format!(
            "{} #{i}: kind {kind} of {surface:?} moved {moved:e}",
            fuzz::replay()
        );
        assert!(
            farthest <= bound + rounding,
            "{what}: {farthest:e} past {bound:e}"
        );
        // Loose by no more than its terms are many. A meridian's centre is
        // the major radius from the axis, and a move of it turns the plane
        // it is read against by as much more as that is short.
        let loose = 20.0 + 2.0 * small / big.abs();
        assert!(
            moved > 0.01 * big.abs() || bound <= loose * moved + rounding,
            "{what}: {bound:e}"
        );
    }
}

/// **A parallel edge turned off its torus is met by no parallel leg**: the
/// inner parallel at one height, leant and shifted, against the outer
/// parallel at that height, whose circle is the longer, so that it crosses
/// the leant plane past the edge's stand though the edge is half a metre
/// away. The plane's section by the torus holds both, and the edge is all
/// but its own mirror through the torus's centre, so nothing but the
/// root's reach, which is the edge's whole turn, tells that it is not the
/// edge's.
///
/// Mutants: the reach dropped; the edge's ends not cleared of it.
#[test]
fn a_leant_parallel_edge_is_met_by_no_parallel_leg() {
    let (v, lean, shift) = (1.0_f64, 0.45e-9_f64, 0.1e-9);
    let height = SMALL * v.sin();
    let (inner, outer) = (Leg::Parallel(PI - v), Leg::Parallel(v));
    let band = band(1e-11);
    for (x, y) in [(shift, 0.0), (-shift, 0.0), (0.0, shift), (0.0, -shift)] {
        let edge = Curve3::circle(
            Point3::new(x, y, height),
            Vec3::new(lean.sin(), 0.0, lean.cos()),
            size(BIG - SMALL * v.cos()),
            Vec3::new(0.0, 1.0, 0.0),
        );
        assert!(outer.depth(&edge) > stand(&edge) + 1e-11);
        let face = FACE.surface();
        let twin: geom::Surface<Interval> = face.fixture_at(geom_core::lift::Embed);
        let lifted = edge.fixture_at(geom_core::lift::Embed);
        for leg in [inner, outer] {
            for got in [
                met(&edge, leg, &face, band, alone),
                met(&lifted, leg, &twin, band, enclosed),
            ] {
                assert!(
                    got.as_ref().is_none_or(Vec::is_empty),
                    "shifted ({x:e}, {y:e}), {leg:?}: {got:?}"
                );
            }
        }
    }
}
