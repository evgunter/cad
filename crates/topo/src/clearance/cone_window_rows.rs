//! **A cone face's walk window is decided from the face** ([`face_window`]):
//! a wall patch on one nappe, its bottom rim a circle or an ellipse, whole,
//! slit or with a hole in it, takes its loop's span in azimuth where the
//! face is its loop's bounded side, and every point of the face lies in it.
//! The complement, a face with a spline rim, one with the apex for a corner or
//! inside, and one whose loops wind take the whole turn. Both scalars are
//! read, `f64` and `Interval`: each wall at both, and the smaller rows a case
//! at each. The band about the axis and the ball are `f64`'s alone, as their
//! rows say.

use super::{Budgets, ClearanceBound, Side, Sweep, Which, window_of};
use crate::euler::{FaceSurface, MefSite, MevCreated, MevSite};
use crate::injective::TURN;
use crate::test_support_fixtures::{brick, set_sheet_sense};
use crate::{Body, FaceKey};
use geom::{Curve3, Surface};
use geom_brep::{
    CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve, StatedCurve, SurfacePair,
};
use geom_core::{Band, Decide, Interval, Point3, Tol, Vec3};

use crate::props::AtRestPolicy;

/// What is cut in a wall's face besides its rim.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Within {
    Nothing,
    /// An edge up the middle ruling from the bottom rim, the face on both
    /// its sides.
    Slit,
    /// A four-sided hole about the wall's middle.
    Hole,
}

/// **A cone's wall patch**: `us` by `vs`, the slants signed, on the cone of
/// half-angle `alpha` whose apex, axis and seam are `apex`, `axis`, `u_ref`.
/// Its bottom rim (`vs.0`) is cut by the plane through its two ends tilted
/// `tilt` from square to the axis toward the patch's middle: a circle at 0,
/// an ellipse, and past the cone's own slope a branch of a hyperbola, which
/// is stored as a spline.
#[derive(Clone, Copy, Debug)]
struct Wall {
    apex: Point3<f64>,
    axis: Vec3<f64>,
    u_ref: Vec3<f64>,
    alpha: f64,
    us: (f64, f64),
    vs: (f64, f64),
    tilt: f64,
    within: Within,
}

/// The frame of three stated vectors, at `T`.
fn frame<T: Decide>(o: Point3<f64>, z: Vec3<f64>, x: Vec3<f64>) -> geom::Frame<T> {
    let f = T::from_f64;
    geom::Frame::new(o.map(f), z.map(f), x.map(f))
}

impl Wall {
    fn upright(alpha: f64, us: (f64, f64), vs: (f64, f64)) -> Self {
        Self {
            apex: Point3::origin(),
            axis: Vec3::unit_z(),
            u_ref: Vec3::unit_x(),
            alpha,
            us,
            vs,
            tilt: 0.0,
            within: Within::Nothing,
        }
    }

    /// The wall on a frame turned off every axis and moved off the origin.
    fn turned(self) -> Self {
        let axis = Vec3::new(0.48, -0.6, 0.64);
        let u_ref = axis.cross(Vec3::unit_x()).normalize();
        Self {
            apex: Point3::new(0.3, -1.2, 0.5),
            axis,
            u_ref,
            ..self
        }
    }

    fn radial(&self, u: f64) -> Vec3<f64> {
        self.u_ref * u.cos() + self.axis.cross(self.u_ref) * u.sin()
    }

    /// The cone's point at `(u, v)`, spelled from the chart's statement.
    fn at(&self, u: f64, v: f64) -> Point3<f64> {
        let (sin, cos) = self.alpha.sin_cos();
        self.apex + self.axis * (v * cos) + self.radial(u) * (v * sin)
    }

    /// `tan α·tan tilt`, the eccentricity of the bottom rim.
    fn e(&self) -> f64 {
        self.alpha.tan() * self.tilt.tan()
    }

    /// The bottom rim's slant at azimuth `u`.
    fn bottom(&self, u: f64) -> f64 {
        let (half, mid) = (0.5 * (self.us.1 - self.us.0), 0.5 * (self.us.0 + self.us.1));
        self.vs.0 * (1.0 + self.e() * half.cos()) / (1.0 + self.e() * (u - mid).cos())
    }

    fn surface<T: Decide + AtRestPolicy>(&self) -> Surface<T> {
        Surface::Cone(geom::Cone::at_apex(
            frame(self.apex, self.axis, self.u_ref),
            geom::ConeSlope::fixture_half_angle(T::from_f64(self.alpha)),
        ))
    }

    /// The arc of the parallel at slant `v` from azimuth `from` to `to`.
    fn parallel<T: Decide + AtRestPolicy>(
        &self,
        body: &mut Body<T>,
        cone: crate::geometry::SurfaceKey,
        v: f64,
        (from, to): (f64, f64),
    ) -> EdgeCurveSpec<T> {
        let f = T::from_f64;
        let (sin, cos) = self.alpha.sin_cos();
        let centre = self.apex + self.axis * (v * cos);
        let plane = body.add_surface(Surface::Plane {
            frame: frame(centre, self.axis, self.u_ref),
        });
        let axis = if to > from { self.axis } else { -self.axis };
        // On the lower nappe the azimuth `u` is the ray `−radial(u)`.
        let seam = self.radial(from) * v.signum();
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(cone, plane),
                selector: CurveSelector::Witness(self.at(0.5 * (from + to), v).map(f)),
            },
            carrier: StatedCurve::new(Curve3::circle(
                centre.map(f),
                axis.map(f),
                geom_core::Size::fixture(f(v.abs() * sin)),
                seam.map(f),
            )),
            param_start: f(0.0),
            param_end: f((to - from).abs()),
        }
    }

    /// The bottom rim, from `us.0` to `us.1`.
    fn rim<T: Decide + AtRestPolicy>(
        &self,
        body: &mut Body<T>,
        cone: crate::geometry::SurfaceKey,
    ) -> EdgeCurveSpec<T> {
        let f = T::from_f64;
        if self.tilt == 0.0 {
            return self.parallel(body, cone, self.vs.0, self.us);
        }
        let mid = 0.5 * (self.us.0 + self.us.1);
        let normal = self.axis * self.tilt.cos() + self.radial(mid) * self.tilt.sin();
        if self.e() > 1.0 {
            return self.hyperbola(body, cone, normal);
        }
        let (near, far) = (
            self.at(mid, self.bottom(mid)),
            self.at(
                mid + core::f64::consts::PI,
                self.bottom(mid + core::f64::consts::PI),
            ),
        );
        let centre = near + (far - near) * 0.5;
        let major = near - centre;
        let toward = major.normalize();
        // The semi-minor axis is the geometric mean of the two vertices'
        // radii about the cone's axis.
        let minor =
            (self.bottom(mid) * self.bottom(mid + core::f64::consts::PI)).sqrt() * self.alpha.sin();
        let end = self.at(self.us.1, self.vs.0) - centre;
        let t = (end.dot(normal.cross(toward)) / minor).atan2(end.dot(toward) / major.norm());
        let plane = body.add_surface(Surface::Plane {
            frame: frame(centre, normal, toward),
        });
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(cone, plane),
                selector: CurveSelector::Witness(near.map(f)),
            },
            carrier: StatedCurve::new(
                Curve3::ellipse(
                    centre.map(f),
                    normal.map(f),
                    geom_core::Size::fixture(f(major.norm())),
                    geom_core::Size::fixture(f(minor)),
                    toward.map(f),
                )
                .expect("the rim's section"),
            ),
            param_start: f(-t),
            param_end: f(t),
        }
    }

    /// The bottom rim where its plane, square to `normal`, cuts the cone in a
    /// hyperbola: the arc of it between the rim's ends, a rational quadratic.
    /// Its middle control point is where the ends' tangents meet, on the line
    /// from the chord's middle through the arc's, since the arc is its own
    /// mirror image; its middle weight puts the arc's middle on the curve.
    fn hyperbola<T: Decide + AtRestPolicy>(
        &self,
        body: &mut Body<T>,
        cone: crate::geometry::SurfaceKey,
        normal: Vec3<f64>,
    ) -> EdgeCurveSpec<T> {
        let f = T::from_f64;
        let (half, mid) = (0.5 * (self.us.1 - self.us.0), 0.5 * (self.us.0 + self.us.1));
        let (from, to) = (self.at(self.us.0, self.vs.0), self.at(self.us.1, self.vs.0));
        let vertex = self.at(mid, self.bottom(mid));
        let chord = from + (to - from) * 0.5;
        // The slant's rate at the far end, off `v·(1 + e·cos Δ)` constant.
        let e = self.e();
        let rate = self.vs.0 * e * half.sin() / (1.0 + e * half.cos());
        let (sin, cos) = self.alpha.sin_cos();
        let round = self.axis.cross(self.radial(self.us.1));
        let tangent =
            (self.axis * cos + self.radial(self.us.1) * sin) * rate + round * (self.vs.0 * sin);
        // The tangent at `to` meets the mirror plane, square to the chord.
        let across = to - chord;
        let middle = to - tangent * (across.norm_squared() / tangent.dot(across));
        let weight = (vertex - chord).norm() / (middle - vertex).norm();
        let arc = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![from, middle, to],
            vec![1.0, weight, 1.0],
        );
        let plane = body.add_surface(Surface::Plane {
            frame: frame(vertex, normal, across.normalize()),
        });
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(cone, plane),
                selector: CurveSelector::Witness(vertex.map(f)),
            },
            carrier: StatedCurve::new(Curve3::Nurbs(std::sync::Arc::new(
                arc.unwrap().fixture_at(f),
            ))),
            param_start: f(0.0),
            param_end: f(1.0),
        }
    }

    /// The wall as a sheet, its face the patch where `patch` and the rest of
    /// the cone where not, its sense turned with its loop where `revert`. A
    /// wall whose rim is at the apex (`vs.0` zero) has the apex for a corner,
    /// and no rim.
    fn build<T: Decide + AtRestPolicy>(&self, patch: bool, revert: bool) -> (Body<T>, FaceKey) {
        let tol = Tol::witness();
        let at = |u, v| self.at(u, v).map(T::from_f64);
        let ((u0, u1), (_, v1)) = (self.us, self.vs);
        let mut body = Body::<T>::new();
        let seed = body.mvfs(at(u0, self.vs.0), FaceSense::ALONG).unwrap();
        let cone = body
            .set_face_surface(
                seed.face,
                FaceSurface::New {
                    surface: self.surface(),
                    sense: FaceSense::ALONG,
                },
            )
            .unwrap();
        let fan = |he| MevSite::Fan { he1: he, he2: he };
        let site = MevSite::Lone {
            r#loop: seed.r#loop,
        };
        let (first, up) = if self.vs.0 == 0.0 {
            let up = body.mev_line(site, at(u1, v1), tol).unwrap();
            (up.he_plus, up)
        } else {
            let rim = self.rim(&mut body, cone);
            let bottom = body.mev(site, at(u1, self.vs.0), rim, tol).unwrap();
            let up = body.mev_line(fan(bottom.he_minus), at(u1, v1), tol);
            (bottom.he_plus, up.unwrap())
        };
        let top = self.parallel(&mut body, cone, v1, (u1, u0));
        let top = body.mev(fan(up.he_minus), at(u0, v1), top, tol).unwrap();
        let he = body
            .find_half_edge(seed.face, top.vertex, up.vertex)
            .unwrap();
        let face = body
            .mef(
                MefSite::Chords {
                    he1: he,
                    he2: first,
                },
                EdgeCurveSpec::line_between(at(u0, v1), at(u0, self.vs.0)),
                FaceSurface::Shared {
                    key: cone,
                    sense: FaceSense::ALONG,
                },
                tol,
            )
            .unwrap()
            .face;
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        // The patch's side, whichever way the loop runs under the normal.
        set_sheet_sense(&mut body, face, FaceSense::of_same_sense(false), tol);
        if self.within != Within::Nothing {
            self.cut_within(&mut body, face, cone, up);
        }
        let mut body = if revert { body.revert().unwrap() } else { body };
        if !patch {
            let sense = body.proven_face(face).sense();
            body.set_face_sense(face, !sense).unwrap();
            // The flip drops the face's images: on a cone they are stated on
            // the face's side.
            crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        }
        (body, face)
    }

    /// An edge into the wall from its far ruling's top, and, for a hole, the
    /// four-sided loop at that edge's end with the edge taken away.
    fn cut_within<T: Decide + AtRestPolicy>(
        &self,
        body: &mut Body<T>,
        face: FaceKey,
        cone: crate::geometry::SurfaceKey,
        up: MevCreated,
    ) {
        let tol = Tol::witness();
        let place = |u, v| self.at(u, v).map(T::from_f64);
        let along = |f: f64, (a, b): (f64, f64)| a + (b - a) * f;
        let (ua, ub) = (along(0.4, self.us), along(0.6, self.us));
        let leaving = |body: &Body<T>, v| {
            let outer = body.get_face(face).unwrap().outer;
            let first = match body.get_loop(outer).unwrap().boundary {
                crate::LoopBoundary::Cycle { first } => first,
                _ => unreachable!("a cycle"),
            };
            let cycle = body.loop_cycle(first).unwrap();
            cycle
                .into_iter()
                .find(|&h| body.get_half_edge(h).unwrap().start == v)
                .expect("the face's loop passes the vertex")
        };
        let fan = |he| MevSite::Fan { he1: he, he2: he };
        // Along the top rim's own parallel would lie on it, so the edge drops
        // a ruling from a vertex put on the rim there.
        let rim = body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let c = body.edge(e).unwrap().certified().unwrap();
                matches!(c.carrier(), Curve3::Circle(..))
                    && body
                        .edge_vertices(e)
                        .is_some_and(|(p, q)| p == up.vertex || q == up.vertex)
            })
            .expect("the top rim");
        // The top rim runs from `us.1` down to `us.0`.
        let m = body
            .split_edge(rim, T::from_f64(self.us.1 - ub), tol)
            .unwrap()
            .vertex;
        let v = |f: f64| along(f, (self.bottom(ub).max(self.bottom(ua)), self.vs.1));
        let (inner, outer) = (v(0.4), v(0.7));
        let he = leaving(body, m);
        let drop = body.mev_line(fan(he), place(ub, outer), tol).unwrap();
        if self.within == Within::Slit {
            crate::pcurves::mint_pcurves(body, tol).unwrap();
            return;
        }
        let mut at = drop.vertex;
        for (to, spec) in [
            (place(ua, outer), Some((outer, (ub, ua)))),
            (place(ua, inner), None),
            (place(ub, inner), Some((inner, (ua, ub)))),
        ] {
            let he = leaving(body, at);
            let made = match spec {
                Some((v, us)) => {
                    let arc = self.parallel(body, cone, v, us);
                    body.mev(fan(he), to, arc, tol).unwrap()
                }
                None => body.mev_line(fan(he), to, tol).unwrap(),
            };
            at = made.vertex;
        }
        body.mef(
            MefSite::Chords {
                he1: leaving(body, drop.vertex),
                he2: leaving(body, at),
            },
            EdgeCurveSpec::line_between(place(ub, outer), place(ub, inner)),
            FaceSurface::Shared {
                key: cone,
                sense: body.proven_face(face).sense(),
            },
            tol,
        )
        .unwrap();
        body.kemr(drop.he_plus, drop.he_minus).unwrap();
        crate::pcurves::mint_pcurves(body, tol).unwrap();
    }
}

/// The walls whose window is their span: a sharp, a square and a flat cone;
/// three spans, one across the seam and one nearly a turn; far from the apex,
/// near it, and on the other nappe; each two of these together once; a circle
/// and an ellipse for the bottom rim; upright and turned.
fn walls() -> Vec<Wall> {
    let mut out = Vec::new();
    for (i, alpha) in [0.1, core::f64::consts::FRAC_PI_4, 1.3]
        .into_iter()
        .enumerate()
    {
        for (j, us) in [(0.3, 1.9), (5.8, 6.9), (-3.0, 3.0)]
            .into_iter()
            .enumerate()
        {
            let vs = [(0.5, 1.4), (1e-3, 1.0), (-0.5, -1.4)][(i + j) % 3];
            for tilt in [0.0, 0.4_f64] {
                let wall = Wall {
                    tilt: (tilt / alpha.tan()).atan(),
                    ..Wall::upright(alpha, us, vs)
                };
                out.push(wall);
                out.push(wall.turned());
            }
        }
    }
    out
}

/// Whether a window is a turn wide, from wherever it starts.
fn whole(u: (f64, f64)) -> bool {
    u.1 - u.0 >= TURN
}

/// The kinds of image a rim may have.
#[derive(Clone, Copy, Debug)]
enum Rim {
    Ellipse,
    Spline,
}

/// Whether one of the face's images is a `rim`'s, every step of its loops
/// having one: a missing image leaves a window with nothing to say.
fn imaged<T: Decide>(body: &Body<T>, face: FaceKey, rim: Rim) -> bool {
    let steps = crate::cover::face_window_steps(body, face);
    let images = steps.iter().flat_map(|l| &l.steps).map(|step| {
        let (_, image, _) = step.as_ref().expect("every step has an image");
        match rim {
            Rim::Ellipse => matches!(image, Pcurve::FocalSection(_)),
            Rim::Spline => matches!(image, Pcurve::Projected(_)),
        }
    });
    images.fold(false, |any, is| any | is)
}

/// A wall's window in `u` and whether its loop has a `rim` image, at `f64` and
/// at `Interval`. A macro over the two: a function would carry the window
/// door's bound on its scalar.
macro_rules! windows {
    ($wall:expr, $patch:expr, $revert:expr, $rim:expr) => {
        [
            ("f64", windows!(@ f64, $wall, $patch, $revert, $rim)),
            ("Interval", windows!(@ Interval, $wall, $patch, $revert, $rim)),
        ]
    };
    (@ $t:ty, $wall:expr, $patch:expr, $revert:expr, $rim:expr) => {{
        let (body, face) = $wall.build::<$t>($patch, $revert);
        let w = window_of(&body, face, Which::First, None).unwrap();
        (imaged(&body, face, $rim), w.u)
    }};
}

/// How much wider than its patch a window may be where every image is read by its
/// rate.
const HAIR: f64 = 1e-6;

/// Every sampled point of the patch lies in the window `u`, its azimuth read
/// off the point itself, and the window is no wider than the patch by more
/// than `hair`: a spline rim's image is read by its boxes, which stand off it.
fn holds_the_patch(what: &str, wall: &Wall, u: (f64, f64), hair: f64) {
    let (u0, u1) = wall.us;
    let band = Band::linear(Tol::witness()).unwrap().zero();
    assert!(
        u.1 - u.0 < u1 - u0 + hair.max(200.0 * band) && u.1 - u.0 < TURN,
        "{what}: the window ends where the face does: {u:?}"
    );
    let v_ref = wall.axis.cross(wall.u_ref);
    for i in 0..=64 {
        let at = u0 + (u1 - u0) * f64::from(i) / 64.0;
        for j in 0..=4 {
            let rim = wall.bottom(at);
            let d = wall.at(at, rim + (wall.vs.1 - rim) * f64::from(j) / 4.0) - wall.apex;
            // The chart's azimuth, on the point's own nappe.
            let d = d * d.dot(wall.axis).signum();
            let az = d.dot(v_ref).atan2(d.dot(wall.u_ref));
            let lifted = az + ((u.0 - az) / TURN).ceil() * TURN;
            assert!(
                lifted <= u.1,
                "{what}: the face's azimuth {at} lies outside {u:?}"
            );
        }
    }
}

/// **Every point of a cone's patch lies in its window, which ends where the
/// patch does**, under either sense and with its bit on either side of the loop:
/// what such a loop leaves runs off the cone's open end and is no face
/// (`docs/DESIGN.md` `[topology.operators]`). Red if the
/// window misses part of the face (read without the lift across the seam, or
/// without the slack), if the lower nappe is read a half turn off, or if a
/// patch takes the whole turn, as where the side is asked for.
#[test]
fn a_cone_window_holds_its_face_and_ends_where_it_does() {
    for wall in walls() {
        for revert in [false, true] {
            for patch in [true, false] {
                for (lane, (ellipse, u)) in windows!(wall, patch, revert, Rim::Ellipse) {
                    let what = format!("{lane} {wall:?} patch {patch} reverted {revert}");
                    assert_eq!(ellipse, wall.tilt != 0.0, "{what}: the rim");
                    holds_the_patch(&what, &wall, u, HAIR);
                }
            }
        }
    }
}

/// **A face with a spline rim keeps its loop's span**, whichever side its bit
/// names: a patch cut by a plane steeper than the cone, along a hyperbola,
/// on one nappe and across the seam on the other. Red if the window asks for
/// more than that its loops close: a spline's image is not read by its rate.
#[test]
fn a_cone_face_with_a_spline_rim_keeps_its_span() {
    let steep = |alpha: f64, us, vs| Wall {
        tilt: (1.6 / alpha.tan()).atan(),
        ..Wall::upright(alpha, us, vs)
    };
    let up = steep(0.4, (0.3, 1.9), (0.5, 1.4));
    let down = steep(1.0, (5.8, 6.9), (-0.5, -1.4));
    for (what, wall, (spline, u)) in [
        ("up", up, windows!(@ f64, up, true, false, Rim::Spline)),
        (
            "down, its other bit, at Interval",
            down,
            windows!(@ Interval, down, false, true, Rim::Spline),
        ),
    ] {
        assert!(spline, "{what}: a spline's image");
        holds_the_patch(what, &wall, u, 0.05);
    }
}

/// Reads the window of a wall with a slit or a hole in it, whose face has so
/// many rings and so many steps in its outer loop.
macro_rules! holds_the_patch_within {
    ($t:ty, $within:expr, $us:expr, $revert:expr, $loops:expr) => {
        let wall = Wall {
            within: $within,
            ..Wall::upright(0.6, $us, (0.5, 1.4))
        };
        let (mut body, face) = wall.build::<$t>(true, $revert);
        let edges = crate::cover::face_window_steps(&body, face)[0].steps.len();
        let rings = body.get_face(face).unwrap().rings.len();
        assert_eq!((rings, edges), $loops, "{wall:?}: the loops");
        let w = window_of(&body, face, Which::First, None).unwrap();
        holds_the_patch(&format!("{wall:?}"), &wall, w.u, HAIR);
        // The same face with a hole in the slot of its outer loop.
        let record = body.get_face_mut(face).unwrap();
        if let Some(ring) = record.rings.pop() {
            record
                .rings
                .push(core::mem::replace(&mut record.outer, ring));
            let w = window_of(&body, face, Which::First, None).unwrap();
            holds_the_patch(&format!("{wall:?}, its hole first"), &wall, w.u, HAIR);
        }
    };
}

/// **A slit in the patch leaves its window as it is.** Red if its edge, walked
/// both ways, turns the loop's side.
#[test]
fn a_cone_window_reads_past_a_slit() {
    holds_the_patch_within!(f64, Within::Slit, (0.3, 1.9), false, (0, 7));
}

/// **A hole in the patch leaves its window as it is**, at `Interval`, in either
/// slot: which loop is called the outer one says nothing of the face. Red if a
/// ring abandons the window, or if the first loop alone is read, whose span is
/// then the hole's.
#[test]
fn a_cone_window_reads_past_a_hole() {
    holds_the_patch_within!(Interval, Within::Hole, (5.8, 6.9), true, (1, 5));
}

/// **A face with the apex for a corner, one the apex is in, and one whose
/// loops wind take the whole turn**: a sector from the apex on either nappe, a
/// cap bounded by one circle about it, and a band between two. The band's
/// fixture is built at `f64` alone.
#[test]
fn a_cone_face_at_its_apex_or_about_its_axis_takes_the_whole_turn() {
    let tol = Tol::witness();
    let sector = |v| Wall::upright(0.6, (0.3, 1.9), (0.0, v));
    let (_, up) = windows!(@ f64, sector(1.4), true, false, Rim::Ellipse);
    let (_, down) = windows!(@ Interval, sector(-1.4), true, false, Rim::Ellipse);
    let (cap, cap_face) = crate::test_support_fixtures::cone_cap(0.5, 1.0, tol);
    let (at, at_face) = crate::test_support_fixtures::cone_cap_in::<Interval>(0.5, 1.0, tol);
    let (mut band, band_face) = crate::test_support_fixtures::seamless_cone_band(0.5, 1.0, tol);
    crate::pcurves::mint_pcurves(&mut band, tol).unwrap();
    for (what, u) in [
        ("a sector from the apex", up),
        ("one down the other nappe, at Interval", down),
        (
            "a cap",
            window_of(&cap, cap_face, Which::First, None).unwrap().u,
        ),
        (
            "a cap at Interval",
            window_of(&at, at_face, Which::First, None).unwrap().u,
        ),
        (
            "a band",
            window_of(&band, band_face, Which::First, None).unwrap().u,
        ),
    ] {
        assert!(whole(u), "{what}: {u:?}");
    }
}

/// What a sweep at 0.01 says of a wall and of a brick `2 mm` wide at the
/// azimuth `u`, on the parallel at slant 1.2: whether it reads them clear.
macro_rules! reads_clear {
    ($t:ty, $wall:expr, $revert:expr, $at:expr) => {{
        let tol = Tol::witness();
        let (patch, face) = $wall.build::<$t>(true, $revert);
        let own = Side {
            body: &patch,
            faces: vec![face],
        };
        let own = own
            .windows(
                Which::First,
                geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
            )
            .unwrap();
        let sweep = Sweep {
            bound: ClearanceBound::at_least(0.01),
            band: Band::linear(tol).unwrap(),
            budgets: Budgets {
                max_cell_depth: super::DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 256,
            },
        };
        $at.map(|u| {
            let at = $wall.at(u, 1.2 * $wall.vs.0.signum());
            let about = |x: f64| (x - 1e-3, x + 1e-3);
            let near: Body<$t> = brick(about(at.x), about(at.y), about(at.z), tol);
            let other = Side {
                body: &near,
                faces: near.faces().map(|(k, _)| k).collect(),
            };
            let other = other
                .windows(
                    Which::Second,
                    geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
                )
                .unwrap();
            let report = sweep.run(&own, &other, false, |_| {
                Err::<(), _>("no witness".to_owned())
            });
            matches!(report.verdict, super::BoundVerdict::Holds)
        })
    }};
}

/// The azimuths [`reads_clear`] is asked at: `0.003` inside each end of the
/// wall, and across the axis from its middle.
fn ends_and_across(wall: &Wall) -> [f64; 3] {
    let (u0, u1) = wall.us;
    let across = 0.5 * (u0 + u1) + core::f64::consts::PI;
    [u0 + 0.003, u1 - 0.003, across]
}

/// **A brick through a cone's wall just inside either end of its window is
/// never read clear of it**, and one across the axis is: on three slopes, three
/// spans, either nappe, a circle and an ellipse for a rim, the sense turned from
/// one wall to the next, at `f64`; at `Interval` on a wall across the seam of
/// each slope. The verifier confirms nothing, so only a walk that read every cell pair clear
/// says so. Red if the window stops 0.02 short of the face at either end.
#[test]
fn a_brick_at_either_end_of_a_cones_window_is_never_read_clear() {
    let mut revert = false;
    for alpha in [0.2_f64, 0.6, 1.2] {
        for us in [(5.8, 6.9), (0.3, 1.9), (-3.0, 3.0)] {
            for vs in [(0.5, 2.0), (-0.5, -2.0)] {
                for tilt in [0.0, 0.4_f64] {
                    let wall = Wall {
                        tilt: (tilt / alpha.tan()).atan(),
                        ..Wall::upright(alpha, us, vs)
                    };
                    let at = ends_and_across(&wall);
                    let got = reads_clear!(f64, wall, revert, at);
                    assert_eq!(got, [false, false, true], "{wall:?} reverted {revert}");
                    revert = !revert;
                }
                // One wall on, so a wall and its other rim, and its other
                // nappe, are not always of one sense.
                revert = !revert;
            }
        }
        let wall = Wall::upright(alpha, (5.8, 6.9), (0.5, 2.0));
        let got = reads_clear!(Interval, wall, revert, ends_and_across(&wall));
        assert_eq!(got, [false, false, true], "Interval {wall:?}");
    }
}

/// The rectangle that the boolean's first question of two implicit faces reads
/// a wall over (`cover::implicit_face`), its turn as numbers.
macro_rules! second_reader {
    ($t:ty, $wall:expr, $revert:expr) => {{
        let (body, face) = $wall.build::<$t>(true, $revert);
        let band = Band::linear(Tol::witness()).unwrap();
        let cover = crate::cover::face_cover(&body, face, band);
        crate::cover::implicit_face(&body, face, &cover, band).unwrap()
    }};
}

/// **The window's second reader holds the wall and ends where it does**, on
/// either nappe and across the seam, at both scalars. Red if the
/// rectangle's turn is short of the wall at either end, or whole.
#[test]
fn a_cones_wall_lies_in_the_rectangle_its_first_question_reads() {
    use geom_core::CertifiedEnclosure as _;
    for (us, vs, revert) in [
        ((0.3, 1.9), (0.5, 2.0), false),
        ((5.8, 6.9), (-0.5, -2.0), true),
    ] {
        let wall = Wall::upright(0.6, us, vs).turned();
        let turn = second_reader!(f64, wall, revert).chart.turn;
        holds_the_patch(&format!("{wall:?}"), &wall, turn, HAIR);
        let (lo, hi) = second_reader!(Interval, wall, revert).chart.turn;
        // The turn that every member's holds.
        let end = |x: Interval| x.certified_bracket().unwrap().pair();
        holds_the_patch(
            &format!("Interval {wall:?}"),
            &wall,
            (end(lo).1, end(hi).0),
            HAIR,
        );
    }
}

/// **A ball through a cone's wall beside an end of its window is never cleared
/// of it, and one off the wall is**, by the boolean's first question of two
/// implicit faces. A ball a fortieth of the wall's slant across, at the lower
/// end of a wall on one nappe and at the upper end of one on the other across the
/// seam, the ball asked first and then the wall. Red if the rectangle that
/// holds the wall is `0.1` short of it at either end. The question's patches are
/// `f64`'s alone.
#[test]
fn a_ball_through_a_cones_wall_beside_its_windows_end_is_never_cleared() {
    use geom_brep::{FaceChart, FaceEnds, FacesRead, ImplicitFace, SsiLane, SsiLaneOf};
    let band = Band::linear(Tol::witness()).unwrap();
    let lane = SsiLane::<f64>::marched();
    // How far round the axis a ball of a slant's fortieth reaches.
    let (r, reach) = (0.03, 0.03 / 1.2);
    for (us, vs, upper) in [
        ((0.3, 1.9), (0.5, 2.0), false),
        ((5.8, 6.9), (-0.5, -2.0), true),
    ] {
        let wall = Wall::upright(0.6, us, vs).turned();
        let held = second_reader!(f64, wall, upper);
        let r = r * wall.alpha.sin();
        let (end, off) = if upper {
            (us.1 - reach, us.1 + 0.6)
        } else {
            (us.0 + reach, us.0 - 0.6)
        };
        for (u, through) in [(end, true), (off, false)] {
            let ball = Surface::Sphere {
                frame: frame(
                    wall.at(u, 1.2 * vs.0.signum()),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                ),
                radius: geom::Radius::fixture(r, Tol::witness()),
            };
            let whole = ImplicitFace {
                ends: FaceEnds::Axial((-r, r)),
                chart: FaceChart {
                    turn: (0.0, TURN),
                    along: (-r, r),
                },
            };
            let cone = wall.surface();
            let pair = if upper {
                [(&cone, &held), (&ball, &whole)]
            } else {
                [(&ball, &whole), (&cone, &held)]
            };
            let clear = matches!(lane.implicit_faces(pair, band), FacesRead::Clear(_));
            assert_eq!(clear, !through, "{wall:?}: a ball at azimuth {u}");
        }
    }
}
