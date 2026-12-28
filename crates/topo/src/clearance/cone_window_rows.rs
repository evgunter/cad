//! **A cone face's walk window is decided from the face** ([`window_of`]):
//! a wall patch on one nappe, its bottom rim a circle or an ellipse, whole,
//! slit or with a hole in it, takes its loop's span in azimuth where the
//! face is its loop's bounded side, and every point of the face lies in it.
//! The complement, a face with a spline rim, one the apex is on or in, and
//! one whose loops wind take the whole turn.

use super::{Budgets, ClearanceBound, Side, Sweep, Which, window_of};
use crate::euler::{FaceSurface, MefSite, MevCreated, MevSite};
use crate::injective::TURN;
use crate::test_support_fixtures::{brick, set_sheet_sense};
use crate::{Body, FaceKey};
use geom::{Curve3, Surface};
use geom_brep::{
    CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve, StatedCurve, SurfacePair,
};
use geom_core::{Band, Point3, Tol, Vec3};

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

    fn surface(&self) -> Surface<f64> {
        Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(self.apex, self.axis, self.u_ref),
            geom::ConeSlope::fixture_half_angle(self.alpha),
        ))
    }

    /// The arc of the parallel at slant `v` from azimuth `from` to `to`.
    fn parallel(
        &self,
        body: &mut Body<f64>,
        cone: crate::geometry::SurfaceKey,
        v: f64,
        (from, to): (f64, f64),
    ) -> EdgeCurveSpec<f64> {
        let (sin, cos) = self.alpha.sin_cos();
        let centre = self.apex + self.axis * (v * cos);
        let plane = body.add_surface(Surface::Plane {
            frame: geom::Frame::new(centre, self.axis, self.u_ref),
        });
        let axis = if to > from { self.axis } else { -self.axis };
        // On the lower nappe the azimuth `u` is the ray `−radial(u)`.
        let seam = self.radial(from) * v.signum();
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(cone, plane),
                selector: CurveSelector::Witness(self.at(0.5 * (from + to), v)),
            },
            carrier: StatedCurve::new(Curve3::circle(
                centre,
                axis,
                geom_core::Size::fixture(v.abs() * sin),
                seam,
            )),
            param_start: 0.0,
            param_end: (to - from).abs(),
        }
    }

    /// The bottom rim, from `us.0` to `us.1`.
    fn rim(&self, body: &mut Body<f64>, cone: crate::geometry::SurfaceKey) -> EdgeCurveSpec<f64> {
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
            frame: geom::Frame::new(centre, normal, toward),
        });
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(cone, plane),
                selector: CurveSelector::Witness(near),
            },
            carrier: StatedCurve::new(
                Curve3::ellipse(
                    centre,
                    normal,
                    geom_core::Size::fixture(major.norm()),
                    geom_core::Size::fixture(minor),
                    toward,
                )
                .expect("the rim's section"),
            ),
            param_start: -t,
            param_end: t,
        }
    }

    /// The bottom rim where its plane, square to `normal`, cuts the cone in a
    /// hyperbola: the arc of it between the rim's ends, a rational quadratic.
    /// Its middle control point is where the ends' tangents meet, on the line
    /// from the chord's middle through the arc's, since the arc is its own
    /// mirror image; its middle weight puts the arc's middle on the curve.
    fn hyperbola(
        &self,
        body: &mut Body<f64>,
        cone: crate::geometry::SurfaceKey,
        normal: Vec3<f64>,
    ) -> EdgeCurveSpec<f64> {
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
            frame: geom::Frame::new(vertex, normal, across.normalize()),
        });
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(cone, plane),
                selector: CurveSelector::Witness(vertex),
            },
            carrier: StatedCurve::new(Curve3::Nurbs(std::sync::Arc::new(arc.unwrap()))),
            param_start: 0.0,
            param_end: 1.0,
        }
    }

    /// The wall as a sheet, its face the patch where `patch` and the rest of
    /// the cone where not, its sense turned with its loop where `revert`.
    fn build(&self, patch: bool, revert: bool) -> (Body<f64>, FaceKey) {
        let tol = Tol::witness();
        let ((u0, u1), (_, v1)) = (self.us, self.vs);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(self.at(u0, self.vs.0), FaceSense::ALONG).unwrap();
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
        let rim = self.rim(&mut body, cone);
        let site = MevSite::Lone {
            r#loop: seed.r#loop,
        };
        let bottom = body.mev(site, self.at(u1, self.vs.0), rim, tol).unwrap();
        let up = body.mev_line(fan(bottom.he_minus), self.at(u1, v1), tol);
        let up = up.unwrap();
        let top = self.parallel(&mut body, cone, v1, (u1, u0));
        let top = body
            .mev(fan(up.he_minus), self.at(u0, v1), top, tol)
            .unwrap();
        let he = body
            .find_half_edge(seed.face, top.vertex, up.vertex)
            .unwrap();
        let face = body
            .mef(
                MefSite::Chords {
                    he1: he,
                    he2: bottom.he_plus,
                },
                EdgeCurveSpec::line_between(self.at(u0, v1), self.at(u0, self.vs.0)),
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
    fn cut_within(
        &self,
        body: &mut Body<f64>,
        face: FaceKey,
        cone: crate::geometry::SurfaceKey,
        up: MevCreated,
    ) {
        let tol = Tol::witness();
        let along = |f: f64, (a, b): (f64, f64)| a + (b - a) * f;
        let (ua, ub) = (along(0.4, self.us), along(0.6, self.us));
        let leaving = |body: &Body<f64>, v| {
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
        let m = body.split_edge(rim, self.us.1 - ub, tol).unwrap().vertex;
        let v = |f: f64| along(f, (self.bottom(ub).max(self.bottom(ua)), self.vs.1));
        let (inner, outer) = (v(0.4), v(0.7));
        let he = leaving(body, m);
        let drop = body.mev_line(fan(he), self.at(ub, outer), tol).unwrap();
        if self.within == Within::Slit {
            crate::pcurves::mint_pcurves(body, tol).unwrap();
            return;
        }
        let mut at = drop.vertex;
        for (to, spec) in [
            (self.at(ua, outer), Some((outer, (ub, ua)))),
            (self.at(ua, inner), None),
            (self.at(ub, inner), Some((inner, (ua, ub)))),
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
            EdgeCurveSpec::line_between(self.at(ub, outer), self.at(ub, inner)),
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

/// Whether one of the face's images is as `of` asks, every step of its loops
/// having one.
fn imaged(body: &Body<f64>, face: FaceKey, of: impl Fn(&Pcurve<f64>) -> bool) -> bool {
    let steps = crate::cover::face_window_steps(body, face);
    let images = steps.iter().flat_map(|l| &l.steps).map(|step| {
        let (_, image, _) = step.as_ref().expect("every step has an image");
        of(image)
    });
    // Every step is read: a missing image leaves a window with nothing to say.
    images.fold(false, |any, is| any | is)
}

/// Every sampled point of the patch lies in the window `u`, its azimuth read
/// off the point itself, and the window is no wider than the patch by more
/// than a hair.
fn holds_the_patch(what: &str, wall: &Wall, u: (f64, f64)) {
    let (u0, u1) = wall.us;
    assert!(
        u.1 - u.0 < u1 - u0 + 1e-6 && u.1 - u.0 < TURN,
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

/// **Every point of a cone's patch on its loop's bounded side lies in its
/// window, which ends where the patch does**, under either sense; the same
/// loop with the face on its other side takes the whole turn. Red if the
/// window misses part of the face (read without the lift across the seam, or
/// without the slack), if it is read without the side, if the lower nappe is
/// read a half turn off, or if a patch takes the whole turn.
#[test]
fn a_cone_window_holds_its_face_and_ends_where_it_does() {
    for wall in walls() {
        for revert in [false, true] {
            let what = format!("{wall:?} reverted {revert}");
            let (body, face) = wall.build(true, revert);
            let ellipse = |image: &_| matches!(image, Pcurve::FocalSection(_));
            let curved = wall.tilt != 0.0;
            assert_eq!(imaged(&body, face, ellipse), curved, "{what}: the rim");
            let w = window_of(&body, face, Which::First, None).unwrap();
            holds_the_patch(&what, &wall, w.u);
            let (body, face) = wall.build(false, revert);
            assert_eq!(imaged(&body, face, ellipse), curved, "{what}: the rim");
            let w = window_of(&body, face, Which::First, None).unwrap();
            assert!(whole(w.u), "{what}: the patch's complement: {:?}", w.u);
        }
    }
}

/// **A face with a spline rim takes the whole turn**, on either side of its
/// loop: the patch cut by a plane steeper than the cone, along a hyperbola,
/// on one nappe, and on the other across the seam. A spline's image is not read by its
/// rate, so the loop's side is not decided
/// (`the-walk-window-reads-a-cylinder-faces-side-apart-from-the-rotational-lanes-material-sign`
/// is the reading that would decide it). Red if a side that was not decided
/// is taken for the bounded one.
#[test]
fn a_cone_face_with_a_spline_rim_takes_the_whole_turn() {
    for (alpha, us, vs) in [
        (0.4_f64, (0.3, 1.9), (0.5, 1.4)),
        (1.0, (5.8, 6.9), (-0.5, -1.4)),
    ] {
        let wall = Wall {
            tilt: (1.6 / alpha.tan()).atan(),
            ..Wall::upright(alpha, us, vs)
        };
        for (patch, revert) in [(true, false), (true, true), (false, false), (false, true)] {
            let what = format!("{wall:?} patch {patch} reverted {revert}");
            let (body, face) = wall.build(patch, revert);
            let spline = |image: &_| matches!(image, Pcurve::Projected(_));
            assert!(imaged(&body, face, spline), "{what}: a spline's image");
            let w = window_of(&body, face, Which::First, None).unwrap();
            assert!(whole(w.u), "{what}: {:?}", w.u);
        }
    }
}

/// **A slit or a hole in the patch leaves its window as it is**: the outer
/// loop alone bounds the face's azimuths. Red if a slit's edge, walked both
/// ways, turns the loop's side, or a ring abandons the window.
#[test]
fn a_cone_window_reads_past_a_slit_and_a_hole() {
    for within in [Within::Slit, Within::Hole] {
        for (us, revert) in [((0.3, 1.9), false), ((5.8, 6.9), true)] {
            let wall = Wall {
                within,
                ..Wall::upright(0.6, us, (0.5, 1.4))
            };
            let what = format!("{within:?} {us:?} reverted {revert}");
            let (body, face) = wall.build(true, revert);
            let f = body.get_face(face).unwrap();
            let edges = crate::cover::face_window_steps(&body, face)[0].steps.len();
            assert_eq!(
                (f.rings.len(), edges),
                if within == Within::Hole {
                    (1, 5)
                } else {
                    (0, 7)
                },
                "{what}: the loops"
            );
            let w = window_of(&body, face, Which::First, None).unwrap();
            holds_the_patch(&what, &wall, w.u);
        }
    }
}

/// **A face the apex is in, and one whose loops wind, take the whole turn**:
/// a cap bounded by one circle about the apex, and a band between two.
#[test]
fn a_cone_face_about_its_axis_takes_the_whole_turn() {
    let tol = Tol::witness();
    let (cap, cap_face) = crate::test_support_fixtures::cone_cap(0.5, 1.0, tol);
    let (mut band, band_face) = crate::test_support_fixtures::seamless_cone_band(0.5, 1.0, tol);
    crate::pcurves::mint_pcurves(&mut band, tol).unwrap();
    for (what, body, face) in [("a cap", cap, cap_face), ("a band", band, band_face)] {
        let w = window_of(&body, face, Which::First, None).unwrap();
        assert!(whole(w.u), "{what}: {:?}", w.u);
    }
}

/// **A brick beside a cone's patch is read at either end of its window.** The
/// patch's azimuths `[5.8, 6.9]` wrap the seam. A brick through its wall just
/// inside either end, and one `0.05` off it, are never read to stand `0.2`
/// off; one past the far end is. The verifier confirms nothing, so only a
/// walk that read every cell pair clear says it holds. Red if the window
/// stops short of the face at either end: the brick there then holds.
#[test]
fn a_brick_at_either_end_of_a_cones_window_is_never_read_clear() {
    let tol = Tol::witness();
    let wall = Wall::upright(0.6, (5.8, 6.9), (0.5, 2.0));
    let (patch, face) = wall.build(true, false);
    let own = Side {
        body: &patch,
        faces: vec![face],
    };
    let own = own.windows(Which::First).unwrap();
    let sweep = Sweep {
        bound: ClearanceBound::at_least(0.2),
        band: Band::linear(tol).unwrap(),
        budgets: Budgets {
            max_cell_depth: super::DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 64,
        },
    };
    for (azimuth, out, holds) in [
        (5.801_f64, 0.0, false),
        (6.899, 0.0, false),
        (5.81, 0.05, false),
        (6.89, 0.05, false),
        (7.7, 0.0, true),
    ] {
        let at = wall.at(azimuth, 1.2) + wall.radial(azimuth) * out;
        let near: Body<f64> = brick(
            (at.x - 0.005, at.x + 0.005),
            (at.y - 0.005, at.y + 0.005),
            (at.z - 0.005, at.z + 0.005),
            tol,
        );
        let other = Side {
            body: &near,
            faces: near.faces().map(|(k, _)| k).collect(),
        };
        let other = other.windows(Which::Second).unwrap();
        let report = sweep.run(&own, &other, false, |_| {
            Err::<(), _>("no witness".to_owned())
        });
        assert_eq!(
            matches!(report.verdict, super::BoundVerdict::Holds),
            holds,
            "a brick at azimuth {azimuth}, {out} out: {:?}",
            report.verdict
        );
    }
}
