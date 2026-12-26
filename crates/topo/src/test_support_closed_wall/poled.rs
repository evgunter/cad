//! **Solids whose one spline wall closes round to a point** ([`PoledWall`]):
//! a net closed in one channel, whose side at a pole is one stored point. It is
//! the rounded 16-gon of [`crate::test_support::barrel`] in each section, so
//! every volume is a closed form ([`PoledWall::volume`]). An edge at a pole is a
//! meridian: a solid's loops turn about the pole from one to another, or back
//! along the one they came up.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{ChartAxis, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::{Decide, Point2, Point3, Tol, Vec3};

use super::{closed_wall, exchanged, plant_window, rim};
use crate::construction::{FaceSurface, MefSite, MevSite, Rechart};
use crate::{AtRestPolicy, Body, SurfaceKey};

/// A meridian's three rows of control: each one's radius and height.
type Rows = [(f64, f64); 3];

/// **A wall of revolution of the 16-gon, by its meridian and its chart.** The
/// meridian leaves the axis at `z = 0`; it comes back to it at `z = 1`, or ends
/// on a rim there ([`Self::cup`]). The chart's closed channel is `round`, one
/// turn over `[0, 1]`, and `down` runs its other from the top.
#[derive(Clone, Copy, Debug)]
pub struct PoledWall {
    rows: Rows,
    round: ChartAxis,
    down: bool,
}

impl PoledWall {
    /// The two meridians, an egg's and a cup's, each on its four charts:
    /// between them a pole at each side of the knot rectangle, under either
    /// sense.
    #[must_use]
    pub fn every_chart(cup: bool) -> Vec<Self> {
        let rows = if cup {
            [(0.0, 0.0), (1.2, 0.3), (1.0, 1.0)]
        } else {
            [(0.0, 0.0), (1.6, 0.3), (0.0, 1.0)]
        };
        [ChartAxis::U, ChartAxis::V]
            .into_iter()
            .flat_map(|round| [false, true].map(|down| Self { rows, round, down }))
            .collect()
    }

    /// Whether the wall ends on a rim, and has one pole.
    #[must_use]
    pub fn cup(&self) -> bool {
        self.rows[2].0 > 0.0
    }

    /// The sense of the wall's face, its material inside.
    #[must_use]
    pub fn sense(&self) -> FaceSense {
        if (self.round == ChartAxis::V) == self.down {
            FaceSense::ALONG
        } else {
            FaceSense::AGAINST
        }
    }

    /// **The volume inside a whole turn of the wall**: the section's area by
    /// `∫ r² dz` up the meridian, by Gauss's rule on three points, exact for
    /// the quintic it is.
    #[must_use]
    pub fn volume(&self) -> f64 {
        let [(r0, z0), (r1, z1), (r2, z2)] = self.rows;
        let node = |v: f64| {
            let w = 1.0 - v;
            let r = r0 * w.powi(2) + 2.0 * r1 * v * w + r2 * v.powi(2);
            r.powi(2) * 2.0 * ((z1 - z0) * w + (z2 - z1) * v)
        };
        let off = 0.15_f64.sqrt();
        let sum = (5.0 * node(0.5 - off) + 8.0 * node(0.5) + 5.0 * node(0.5 + off)) / 18.0;
        crate::test_support::barrel_section() * sum
    }

    /// The net at `f64`, closed in `u` and run from the foot.
    fn upright(&self) -> NurbsSurface<f64> {
        closed_wall(self.rows, 1.0, 0.0)
    }

    /// The net on its own chart.
    #[must_use]
    pub fn net<T: Decide>(&self) -> Surface<T> {
        let up = self.upright();
        let mut control = up.control().to_vec();
        if self.down {
            for column in control.chunks_mut(3) {
                column.reverse();
            }
        }
        // A foot on the axis is one point, no `-0` among its zeros.
        for p in &mut control {
            *p = Point3::new(p.x + 0.0, p.y + 0.0, p.z);
        }
        let net = NurbsSurface::new(
            up.knot_values_u().clone(),
            up.knot_values_v().clone(),
            control,
            up.weights().to_vec(),
        )
        .unwrap();
        let net = match self.round {
            ChartAxis::U => net,
            ChartAxis::V => exchanged(&net),
        };
        Surface::Nurbs(Arc::new(net)).fixture_at(geom_core::lift::Embed)
    }

    /// The chart point at the turn `u` and the share `v` up the meridian.
    #[must_use]
    pub fn chart(&self, u: f64, v: f64) -> Point2<f64> {
        let v = if self.down { 1.0 - v } else { v };
        match self.round {
            ChartAxis::U => Point2::new(u, v),
            ChartAxis::V => Point2::new(v, u),
        }
    }

    /// The meridian at the turn `u`, stated as the wall's own iso line.
    fn meridian<T: Decide>(&self, key: SurfaceKey, u: f64) -> EdgeCurveSpec<T> {
        let f = geom_core::test_support::fixture::<T>;
        let u = u.rem_euclid(1.0);
        let foot = closed_wall([(1.0, 0.0); 3], 1.0, 0.0).eval(u, 0.0);
        let control = (self.rows)
            .iter()
            .map(|&(r, z)| Point3::new(r * foot.x + 0.0, r * foot.y + 0.0, z))
            .collect();
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let carrier = NurbsCurve3::new(knots, control, vec![1.0; 3]).unwrap();
        let ends = if self.down { (1.0, 0.0) } else { (0.0, 1.0) };
        self.spec(key, Curve3::Nurbs(Arc::new(carrier)), |unit| {
            match self.round {
                ChartAxis::U => Pcurve::iso_column(f(u), (f(ends.0), f(ends.1)), unit),
                ChartAxis::V => Pcurve::iso_row(f(u), (f(ends.0), f(ends.1)), unit),
            }
        })
    }

    /// The whole rim, from its end at the turn 1 back to its start.
    fn rim_back<T: Decide>(&self, key: SurfaceKey) -> EdgeCurveSpec<T> {
        let f = geom_core::test_support::fixture::<T>;
        let up = self.upright();
        let row: Vec<_> = up
            .control()
            .iter()
            .skip(2)
            .step_by(3)
            .rev()
            .copied()
            .collect();
        let weights = vec![1.0; row.len()];
        let carrier = NurbsCurve3::new(up.knot_values_u().clone(), row, weights).unwrap();
        let v = if self.down { 0.0 } else { 1.0 };
        self.spec(key, Curve3::Nurbs(Arc::new(carrier)), |unit| {
            match self.round {
                ChartAxis::U => Pcurve::iso_row(f(v), (f(1.0), f(0.0)), unit),
                ChartAxis::V => Pcurve::iso_column(f(v), (f(1.0), f(0.0)), unit),
            }
        })
    }

    /// `carrier` over `[0, 1]`, on its image on the wall.
    fn spec<T: Decide>(
        &self,
        key: SurfaceKey,
        carrier: Curve3<f64>,
        image: impl Fn((T, T)) -> Pcurve<T>,
    ) -> EdgeCurveSpec<T> {
        let (zero, one) = (T::zero(), T::one());
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(key, image((zero, one))),
            carrier: geom_brep::StatedCurve::new(carrier.fixture_at(geom_core::lift::Embed)),
            param_start: zero,
            param_end: one,
        }
    }

    /// The rim over the turn `[a, b]`, which may run past the seam.
    fn rim_over(&self, key: SurfaceKey, (a, b): (f64, f64)) -> EdgeCurveSpec<f64> {
        let z = if self.down { 0.0 } else { 1.0 };
        EdgeCurveSpec {
            description: rim(&self.upright(), key, self.round, (a, b), z).description,
            ..rim(&self.upright(), key, self.round, (a, b), 1.0)
        }
    }

    /// A body of one face on the wall, one vertex at the foot and one at the
    /// meridian's top at the turn `u`, and the meridian between them, one face on both its
    /// sides at rest where it is a `wrap` edge.
    fn seeded<T: Decide + AtRestPolicy>(
        &self,
        u: f64,
        wrap: bool,
        tol: Tol,
    ) -> (Body<T>, crate::euler::MevCreated, SurfaceKey) {
        let mut body = Body::<T>::new();
        let sense = self.sense();
        let at = |p: Point3<f64>| p.map(geom_core::test_support::fixture::<T>);
        let seed = body.mvfs(at(self.upright().eval(0.0, 0.0)), sense).unwrap();
        let surface = FaceSurface::New {
            surface: self.net(),
            sense,
        };
        let key = body.set_face_surface(seed.face, surface).unwrap();
        let site = MevSite::Lone {
            r#loop: seed.r#loop,
        };
        let top = at(self.upright().eval(u.rem_euclid(1.0), 1.0));
        let mut spec = self.meridian(key, u);
        if let EdgeDescriptionSpec::Chart { wrap: wraps, .. } = &mut spec.description {
            *wraps = wrap;
        }
        let up = body.mev(site, top, spec, tol).unwrap();
        (body, up, key)
    }

    /// **The solid inside the wall, in one wall face**: its seam a meridian at
    /// the turn `u` that the loop runs up and back. A cup's is at the turn 0,
    /// where its rim starts.
    ///
    /// # Panics
    ///
    /// Where a construction operator refuses.
    #[must_use]
    pub fn whole<T: Decide + AtRestPolicy>(&self, u: f64, tol: Tol) -> Body<T> {
        let (mut body, up, key) = self.seeded::<T>(u, true, tol);
        if self.cup() {
            let site = MefSite::Chords {
                he1: up.he_minus,
                he2: up.he_minus,
            };
            let rim = body
                .mef(site, self.rim_back(key), FaceSurface::Inherit, tol)
                .unwrap();
            topped(&mut body, rim.face, tol);
        }
        body
    }

    /// **An egg in two wall faces ([`Self::halved`] at `cuts`) with a window in
    /// the one between them**, a rectangle of the wall over the turn `over`
    /// inside `cuts`: a ring of that face, which is handed back, and the outline
    /// of one of its own on the same wall. The solid is [`Self::whole`]'s.
    ///
    /// # Panics
    ///
    /// Where a construction operator refuses, or the wall is a cup or runs down.
    #[must_use]
    pub fn windowed(
        &self,
        cuts: (f64, f64),
        over: (f64, f64),
        tol: Tol,
    ) -> (Body<f64>, crate::FaceKey) {
        assert!(!self.cup() && !self.down, "an egg's window on its own rows");
        let mut body = self.halved(cuts, tol);
        let face = body.faces().next().unwrap().0;
        let key = body.get_face(face).unwrap().surface;
        let rise = |u| self.meridian(key, u);
        let on = (&self.upright(), self.round);
        plant_window(&mut body, face, on, rise, (over, (0.25, 0.75)), tol);
        (body, face)
    }

    /// A cup in one wall face ([`Self::whole`]) with a strut in it, the
    /// meridian at the turn `u` from the foot up, and the strut's two halves.
    ///
    /// # Panics
    ///
    /// Where a construction operator refuses, or the wall is an egg.
    #[must_use]
    pub fn strutted(&self, u: f64, tol: Tol) -> (Body<f64>, [crate::HalfEdgeKey; 2]) {
        assert!(self.cup(), "a strut that ends at a pole turns there");
        let mut body = self.whole::<f64>(0.0, tol);
        let from_foot = (body.half_edges())
            .find(|&(he, _)| body.half_edge_start_point(he).unwrap().z == 0.0)
            .unwrap()
            .0;
        let face = body.face_of_half_edge(from_foot).unwrap();
        let key = body.get_face(face).unwrap().surface;
        let site = MevSite::Fan {
            he1: from_foot,
            he2: from_foot,
        };
        let top = self.upright().eval(u, 1.0);
        let strut = body.mev(site, top, self.meridian(key, u), tol).unwrap();
        (body, [strut.he_plus, strut.he_minus])
    }

    /// **The solid inside the wall, in two wall faces**: one over the turn
    /// `[a, b]` and one over the rest, `0 ≤ a < b < 1`.
    ///
    /// # Panics
    ///
    /// Where a construction operator refuses.
    #[must_use]
    pub fn halved(&self, (a, b): (f64, f64), tol: Tol) -> Body<f64> {
        let (mut body, up, key) = self.seeded::<f64>(a, false, tol);
        if !self.cup() {
            self.cut(&mut body, &up, key, b, tol);
            return body;
        }
        let at = up.he_plus;
        let top = self.upright().eval(b, 1.0);
        let up_b = body
            .mev(
                MevSite::Fan { he1: at, he2: at },
                top,
                self.meridian(key, b),
                tol,
            )
            .unwrap();
        let chords = |he1, he2| MefSite::Chords { he1, he2 };
        let near = body
            .mef(
                chords(up.he_minus, up_b.he_minus),
                self.rim_over(key, (a, b)),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap();
        let far = chords(up_b.he_minus, near.he_plus);
        body.mef(
            far,
            self.rim_over(key, (b, a + 1.0)),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
        let face = body.face_of_half_edge(near.he_plus).unwrap();
        topped(&mut body, face, tol);
        body
    }

    /// The wall face of an egg cut by the meridian at the turn `b` too: the
    /// face `up` is on keeps the turn from its own meridian to `b`, and the new
    /// one has the rest.
    fn cut<T: Decide + AtRestPolicy>(
        &self,
        body: &mut Body<T>,
        up: &crate::euler::MevCreated,
        key: SurfaceKey,
        b: f64,
        tol: Tol,
    ) -> crate::euler::MefCreated {
        let site = MefSite::Chords {
            he1: up.he_plus,
            he2: up.he_minus,
        };
        let spec = self.meridian(key, b);
        body.mef(site, spec, FaceSurface::Inherit, tol).unwrap()
    }

    /// **The wedge of an egg over the turn `[a, b]`**, `0 ≤ a < 1` and
    /// `a < b < a + 1`, between the two half planes through its axis, or the
    /// one plane where they are half a turn apart.
    ///
    /// # Panics
    ///
    /// Where a construction operator refuses.
    #[must_use]
    pub fn wedge<T: Decide + AtRestPolicy>(&self, (a, b): (f64, f64), tol: Tol) -> Body<T> {
        let (mut body, up, key) = self.seeded::<T>(a, false, tol);
        let far = self.cut(&mut body, &up, key, b, tol);
        let f = geom_core::test_support::fixture::<T>;
        // The half plane at the turn `u`, facing back along the turn at the
        // wedge's start and on along it at its end.
        let plane = |u: f64, way: f64| {
            let (s, c) = (u * core::f64::consts::TAU).sin_cos();
            let normal = Vec3::new(f(way * -s), f(way * c), f(0.0));
            Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), normal, Vec3::unit_z()),
            }
        };
        let mut planes = vec![Rechart::new(plane(b, 1.0), far.face, FaceSense::ALONG)];
        let mut edge = None;
        #[allow(clippy::float_cmp)] // the caller's own dyadic turns
        if b - a != 0.5 {
            let site = MefSite::Chords {
                he1: far.he_minus,
                he2: up.he_plus,
            };
            let axis = body.mef_chord(site, tol).unwrap();
            planes = vec![
                Rechart::new(plane(a, -1.0), far.face, FaceSense::ALONG),
                Rechart::new(plane(b, 1.0), axis.face, FaceSense::ALONG),
            ];
            edge = Some(axis.edge);
        }
        body.set_face_surfaces_describing(planes, &[], tol).unwrap();
        if let Some(edge) = edge {
            let [one, two] =
                crate::edge_faces(&body, edge).map(|face| body.get_face(face).unwrap().surface);
            let between = EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(one, two),
                selector: geom_brep::CurveSelector::Witness(Point3::new(f(0.0), f(0.0), f(0.5))),
            };
            body.restate_stored_edge(edge, between, tol).unwrap();
        }
        body
    }
}

/// `face` described as the plane at `z = 1`, facing up.
fn topped<T: Decide + AtRestPolicy>(body: &mut Body<T>, face: crate::FaceKey, tol: Tol) {
    let at = Point3::new(T::zero(), T::zero(), T::one());
    let surface = Surface::Plane {
        frame: geom::Frame::new(at, Vec3::unit_z(), Vec3::unit_x()),
    };
    let top = Rechart::new(surface, face, FaceSense::ALONG);
    body.set_face_surfaces_describing(vec![top], &[], tol)
        .unwrap();
}
