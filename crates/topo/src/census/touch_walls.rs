//! **An edge touching a face at a point inside both, read by its walls**
//! ([`walls_over`]): the reading of [`TouchSite::EdgeAtFace`]. The argument
//! for each verdict is in `crates/topo/src/link/README.md`, *An edge touching a
//! face*.
//!
//! [`TouchSite::EdgeAtFace`]: super::TouchSite::EdgeAtFace

use geom::cover::Site;
use geom::{Surface, SurfaceJet};
use geom_core::k_stats::{self, AttemptEnd, Ended, decide};
use geom_core::{Band, Lever, Margin, Point3, Real, Sign, Vec3};

use super::{
    CensusRead, CurvedUnread, Geo, TouchSides, TouchUnread, WedgeRefusal, curved, curved_edge_at,
    line_edge_at, rest_read, strictly_inside, wedge,
};
use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey};

/// **A face's sheet at a point of it, to second order.**
struct Sheet<'a, T: Real> {
    key: FaceKey,
    surface: &'a Surface<T>,
    /// A spline face's jet at its chart's image of the point.
    jet: Option<SurfaceJet<T>>,
    /// That image.
    chart: Option<(T, T)>,
    sense: geom_brep::FaceSense,
    outward: Vec3<T>,
    at: Point3<T>,
}

impl<T: geom_brep::ScalarLanes> Sheet<'_, T> {
    /// How fast the sheet falls away behind its outward normal along `d`, a
    /// vector of its tangent plane: its height over that plane at `x` off
    /// the point is `−falls(x)/2`. Quadratic in `d`, and zero on a plane.
    fn falls(&self, d: Vec3<T>) -> T {
        self.sense.signed(match &self.jet {
            Some(jet) => geom_brep::chart_bend_form(jet, d),
            None => {
                let gradient = geom_brep::implicit_gradient(self.surface, self.at);
                geom_brep::implicit_hessian_form(self.surface, self.at, d) / gradient.norm()
            }
        })
    }

    /// The sheet's least radius of curvature at the point, as an arm.
    fn arm(&self) -> Lever<T> {
        match &self.jet {
            Some(jet) => geom_brep::chart_jet_arm(jet, Lever::session_box()),
            None => geom_brep::curvature_lever_arm(self.surface, self.at),
        }
    }

    /// Whether the material behind the sheet is convex, by the carrier's kind
    /// and the side it is on, so that its tangent plane at the point has all
    /// of it behind it. A cone's is a nappe's, which holds every face on it.
    fn is_convex(&self) -> bool {
        let outer = self.sense.same_sense();
        match self.surface {
            Surface::Plane { .. } => true,
            Surface::Sphere { .. }
            | Surface::Cylinder { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Cone(_)
            | Surface::Spheroid { .. } => outer,
            Surface::Torus { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => false,
        }
    }

    /// The axis or the centre that the empty side of the sheet, a round
    /// hollow, is all within a radius of, and that radius.
    fn hollow(&self) -> Option<(Site<T>, T)> {
        if self.sense.same_sense() {
            return None;
        }
        match self.surface {
            Surface::Sphere { frame, radius, .. } => {
                Some((Site::Point(frame.origin()), radius.get()))
            }
            Surface::Cylinder { frame, radius, .. } => Some((
                Site::Line(geom::Line {
                    origin: frame.origin(),
                    dir: frame.axis_unit(),
                }),
                radius.get(),
            )),
            _ => None,
        }
    }

    /// [`Self::falls`]'s bilinear form.
    fn falls_between(&self, a: Vec3<T>, b: Vec3<T>) -> T {
        (self.falls(a + b) - self.falls(a - b)) * T::from_f64(0.25)
    }

    /// The carrier's point nearest `x`, and how far `x` stands off it, positive
    /// on the empty side. `None` on a spline.
    fn nearest(&self, x: Point3<T>) -> Option<(Point3<T>, T)> {
        use geom_brep::curve_face::carrier_distance;
        let (off, foot) = match *self.surface {
            Surface::Spheroid { frame, radii } => {
                let (off, foot, _) = geom::cover::beside_spheroid(frame, radii, x);
                (off, foot)
            }
            _ => carrier_distance::foot(self.surface, x).map(|n| (n.least, n.foot))?,
        };
        Some((foot, self.sense.signed(off)))
    }

    /// A point of the carrier about `d` off the touch, `d` in its tangent
    /// plane: `d` out, and back to the sheet.
    fn point_out(&self, d: Vec3<T>) -> Option<Point3<T>> {
        let (Some(jet), Some(net)) = (&self.jet, self.surface.spline_chart()) else {
            return self.nearest(self.at + d).map(|(foot, _)| foot);
        };
        let (u, v, chart) = (jet.du, jet.dv, self.chart?);
        let (uu, uv, vv) = (u.dot(u), u.dot(v), v.dot(v));
        let det = uu * vv - uv.powi(2);
        let (du, dv) = (d.dot(u), d.dot(v));
        Some(net.eval(
            chart.0 + (vv * du - uv * dv) / det,
            chart.1 + (uu * dv - uv * du) / det,
        ))
    }
}

/// **The sides of an edge touching a face**, read at `p`, the point where
/// `edge` is tangent to `face` inside both.
///
/// A rest where the direction straight behind the face is outside the edge's
/// wedge and neither wall of the edge goes behind the face
/// ([`Touch::is_clear`]). A crossing where that
/// direction is strictly inside the wedge, or a point that both are known to
/// have is behind the face ([`Touch::crosses`]). In band where neither says.
pub(super) fn walls_over<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    geo: &Geo<T>,
    (edge, face): (EdgeKey, FaceKey),
    p: Point3<T>,
    band: Band,
) -> TouchSides {
    match read(body, geo, (edge, face), p, band) {
        Ok(true) => TouchSides::Rest(rest_read::RestRead::wedges_apart()),
        Ok(false) => TouchSides::Crossing,
        Err(why) => TouchSides::Unread(why),
    }
}

/// [`walls_over`]: whether it is a rest.
fn read<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    geo: &Geo<T>,
    (edge, face): (EdgeKey, FaceKey),
    p: Point3<T>,
    band: Band,
) -> Result<bool, TouchUnread> {
    let unreadable = TouchUnread::Curved(CurvedUnread::Unreadable);
    let surface = |f: FaceKey| {
        let f = body.face(f).ok_or(TouchUnread::Corrupt)?;
        let surface = f.surface().map_err(|_| TouchUnread::PendingFace)?;
        Ok::<_, TouchUnread>((surface, f.sense()))
    };
    let floor = {
        let (surface, sense) = surface(face)?;
        if surface.spline_chart().is_some() {
            return Err(unreadable);
        }
        Sheet {
            key: face,
            surface,
            jet: None,
            chart: None,
            sense,
            outward: geom_brep::implicit_outward_normal(surface, sense, p).vec(),
            at: p,
        }
    };
    let tangent = curved::edge_tangent_at(body, edge, p, band)
        .map_err(super::EdgeUnread::touch)?
        .ok_or(TouchUnread::OffInterior)?;
    let e = match (geo.line_edge(edge), tangent) {
        (Some(line), _) => line_edge_at(body, line, p),
        (None, curved::EdgeTangent::Curved { t, .. }) => {
            curved_edge_at(body, edge, t).map_err(refused)?
        }
        (None, curved::EdgeTangent::Straight(_)) => return Err(unreadable),
    };
    let w = wedge(body, &e, p, band).map_err(refused)?;
    let wall = |key, into, outward, chart: Option<(T, T)>| {
        let (surface, sense) = surface(key)?;
        let jet = match (surface.spline_chart(), chart) {
            (None, _) => None,
            (Some(net), Some((u, v))) => Some(net.ders(u, v)),
            (Some(_), None) => return Err(unreadable),
        };
        let sheet = Sheet {
            key,
            surface,
            jet,
            chart,
            sense,
            outward,
            at: p,
        };
        Ok(Wall::of(sheet, into, tangent.dir(), &floor))
    };
    let walls = [
        wall(e.f_plus, w.own, w.axis.cross(w.own), e.charts[0])?,
        wall(e.f_minus, w.next, w.next.cross(w.axis), e.charts[1])?,
    ];
    let touch = Touch {
        body,
        edge,
        tangent,
        floor: &floor,
        walls,
        band,
    };
    let behind = strictly_inside(&w, w.bare(-floor.outward), band);
    if matches!(behind, Ok(false)) && touch.walls.iter().all(|w| touch.is_clear(w)) {
        return Ok(true);
    }
    if matches!(behind, Ok(true)) || touch.crosses() {
        return Ok(false);
    }
    Err(behind.err().map_or(TouchUnread::InBand, refused))
}

/// Whether one of `attempts` says `sign` of `name`
/// ([`k_stats::read_in_turn`]); one that does not leaves it to the next.
fn any_says<I>(
    name: CensusRead,
    sign: Sign,
    attempts: impl IntoIterator<Item = I>,
    mut attempt: impl FnMut(I) -> Result<bool, AttemptEnd>,
) -> bool {
    let read = k_stats::read_in_turn(name, attempts, |item| {
        let says = attempt(item).and_then(|says| says.then_some(sign).ok_or(AttemptEnd::Unread));
        Ok::<_, core::convert::Infallible>(says.map_err(|ending| Ended { ending, report: () }))
    });
    match read {
        Ok(answer) => answer.is_ok(),
        Err(never) => match never {},
    }
}

/// A wedge's refusal, as a touch's.
fn refused(why: WedgeRefusal) -> TouchUnread {
    match why {
        WedgeRefusal::Inside(_) | WedgeRefusal::Undecided(_) => TouchUnread::InBand,
        WedgeRefusal::Unread(_, why) => why,
    }
}

/// **A wall of the edge over the face.** `into` is its unit direction off the
/// edge, square to the edge's own.
///
/// To second order it stands over the face by
/// `lean·b + sinks·τb + turns·b²/2 + leaves·τ²/2` at `b` off the edge and `τ`
/// along it, `leaves` being how fast the edge itself rises
/// ([`Touch::leaves`]).
struct Wall<'a, T: Real> {
    sheet: Sheet<'a, T>,
    into: Vec3<T>,
    lean: T,
    turns: T,
    sinks: T,
}

impl<'a, T: geom_brep::ScalarLanes> Wall<'a, T> {
    fn of(sheet: Sheet<'a, T>, into: Vec3<T>, t: Vec3<T>, face: &Sheet<'_, T>) -> Self {
        let faces = sheet.outward.dot(face.outward);
        Self {
            lean: into.dot(face.outward),
            turns: face.falls(into) - faces * sheet.falls(into),
            sinks: face.falls_between(t, into) - faces * sheet.falls_between(t, into),
            sheet,
            into,
        }
    }
}

/// An edge touching a face, with its two walls.
struct Touch<'a, T: Real> {
    body: &'a Body<T>,
    edge: EdgeKey,
    tangent: curved::EdgeTangent<T>,
    floor: &'a Sheet<'a, T>,
    walls: [Wall<'a, T>; 2],
    band: Band,
}

/// What reads a wall clear of the face ([`Touch::is_clear`]).
#[derive(Clone, Copy, Debug)]
enum ClearBy {
    /// It is on its own side of the face's tangent plane, and the face on the
    /// other.
    Plane,
    /// It is inside the round hollow that the face is the wall of.
    Hollow,
    /// The face is inside the round hollow that it is the wall of.
    Bore,
    /// It parts from the face close by.
    Parting,
}

impl<T: geom_brep::ScalarLanes> Touch<'_, T> {
    /// **That `wall` goes behind the face by no more than the zero band**, from
    /// the touch out to where it stands certainly off the face, or to the end of
    /// their run beside each other. Asked where the direction straight behind the
    /// face is outside the edge's wedge.
    fn is_clear(&self, wall: &Wall<'_, T>) -> bool {
        let by = [
            ClearBy::Plane,
            ClearBy::Hollow,
            ClearBy::Bore,
            ClearBy::Parting,
        ];
        any_says(CensusRead::TouchWallClears, Sign::Positive, by, |by| {
            let past = match by {
                ClearBy::Parting => return self.parts(wall),
                ClearBy::Plane => self.past_the_plane(wall),
                ClearBy::Hollow => self.past_a_hollow(wall, self.floor, &wall.sheet),
                ClearBy::Bore => self.past_a_hollow(wall, &wall.sheet, self.floor),
            };
            let past = Margin::of(past.ok_or(AttemptEnd::Unread)?);
            Ok(decide(CensusRead::TouchHeldApart, past, self.band)? != Sign::Positive)
        })
    }

    /// **How far `wall` and the face go past the face's tangent plane, each the
    /// wrong way, anywhere**, from above: the greater of the two.
    ///
    /// A convex face does not. Of another its support is read, over its boundary
    /// and its carrier's crests.
    ///
    /// Where both walls are convex, the edge's solid is within the wedge of their
    /// tangent planes, and no direction of it goes behind the plane faster than
    /// the lower wall leaves the edge. Beside a wall that is not, a flat one can
    /// run either way off a curved edge, and so goes behind by its lean whichever
    /// way it leans. Any other wall is read by its support, and by its lean where
    /// the solid runs on.
    fn past_the_plane(&self, wall: &Wall<'_, T>) -> Option<T> {
        let (n, zero) = (self.floor.outward, T::zero());
        let support = |sheet: &Sheet<'_, T>, dir| {
            crate::cover::face_support_along(self.body, sheet.key, sheet.at, dir, self.band)
        };
        let face = if self.floor.is_convex() {
            zero
        } else {
            support(self.floor, n)?
        };
        let [a, b] = &self.walls;
        let own = if a.sheet.is_convex() && b.sheet.is_convex() {
            self.sunk(wall, zero - a.lean.min(b.lean))?
        } else if matches!(wall.sheet.surface, Surface::Plane { .. }) {
            self.sunk(wall, wall.lean.abs())?
        } else {
            support(&wall.sheet, -n)?.max(self.sunk(wall, zero - wall.lean)?)
        };
        Some(face.max(own))
    }

    /// **How deep behind the face's tangent plane `wall` is where it has run as
    /// far as it can**, from above, going behind it by `sinks` a unit off the
    /// edge.
    ///
    /// The run is the whole solid's, and no more than the other solid's beside
    /// the edge: a wall and a face run on where a smooth edge divides them. The
    /// edge's own lean counts over as far as the solid runs along it.
    fn sunk(&self, wall: &Wall<'_, T>, sinks: T) -> Option<T> {
        let zero = T::zero();
        let sinks = sinks.max(zero);
        let (t, n) = (self.tangent.dir(), self.floor.outward);
        let [across, up, along] = self.runs(wall.sheet.key, [n.cross(t), n, t])?;
        let [beside] = self.runs(self.floor.key, [n.cross(t)])?;
        // A point `r` off the edge is `level·r` beside it, or more; and `r` is no
        // more than what it is beside it and what it is up from it together.
        let level = (T::one() - sinks.powi(2)).max(zero).sqrt();
        let run = across.min(beside) + (T::one() - level) * up;
        Some(sinks * run / level.max(T::from_f64(0.5)) + t.dot(n).abs() * along)
    }

    /// How far the whole solid of `face` runs from the touch either way along
    /// each of `axes`, from above. `None` where a face of it has no cover.
    fn runs<const N: usize>(&self, face: FaceKey, axes: [Vec3<T>; N]) -> Option<[T; N]> {
        let solid = self.body.solid_of_face(face)?;
        let mut runs = [T::zero(); N];
        for f in self.body.faces_of_solid(solid)? {
            // cover-reader: examines — a solid read as running farther than it does makes a lean deeper, which leaves the touch in band and never at rest
            let cover = crate::cover::face_cover(self.body, f, self.band).ok()?;
            for (run, axis) in runs.iter_mut().zip(axes) {
                let (lo, hi) = cover.range_along(self.floor.at, axis);
                *run = run.max(T::zero() - lo).max(hi);
            }
        }
        Some(runs)
    }

    /// **How far `inside` goes out of the hollow that `around` is the wall of**,
    /// one of them `wall` and the other the face, from above: by its farthest
    /// from the hollow's centre or axis, and past its own end, where the solid
    /// runs on, by the wall's lean ([`Self::sunk`]).
    fn past_a_hollow(
        &self,
        wall: &Wall<'_, T>,
        around: &Sheet<'_, T>,
        inside: &Sheet<'_, T>,
    ) -> Option<T> {
        let (site, radius) = around.hollow()?;
        // cover-reader: examines — a sheet read as reaching farther than it does leaves the hollow sooner, which leaves the touch in band and never at rest
        let cover = crate::cover::face_cover(self.body, inside.key, self.band).ok()?;
        let sunk = self.sunk(wall, T::zero() - wall.lean)?;
        Some(sunk.max(cover.farthest_from(&site) - radius))
    }

    /// How fast the edge rises off the face: `leaves·τ²/2` at `τ` along it.
    fn leaves(&self) -> T {
        self.tangent.bend().dot(self.floor.outward) + self.floor.falls(self.tangent.dir())
    }

    /// **Whether the edge and `wall` part from the face for certain close by**,
    /// having dipped behind it by no more than the zero band.
    ///
    /// The place is where the second order has the gap at eight escalation
    /// widths, and there the carriers' own gap is read, whole. It has to be at
    /// least half of that, within a quarter of the least radius of curvature.
    /// A third-order term that takes no more than half of the gap there takes
    /// less of it nearer the touch, where it shrinks faster than the gap does;
    /// so the wall is over the face all the way out, but for the dip.
    ///
    /// The edge is asked at its place either way, and the wall at its own where
    /// the second order has it lowest along the edge, and an edge's place
    /// either side of that.
    fn parts(&self, wall: &Wall<'_, T>) -> Result<bool, AttemptEnd> {
        let (zero, two) = (T::zero(), T::from_f64(2.0));
        let gap = self.band.escalate_width().at::<T>() * T::from_f64(8.0);
        let leaves = self.leaves();
        let beside = (two * gap / leaves).sqrt();
        let curve = self.curve().ok_or(AttemptEnd::Unread)?;
        let at = self.param(curve);
        let speed = curve.carrier().deriv(at).norm();
        let mut places = vec![];
        for side in [beside, -beside] {
            places.push((curve.carrier().eval(at + side / speed), beside));
        }
        let bend = wall.turns - wall.sinks.powi(2) / leaves;
        let down = (zero - wall.lean).max(zero);
        let dip = down.powi(2) / (two * bend.max(T::from_f64(f64::MIN_POSITIVE)));
        if decide(CensusRead::TouchWallDips, Margin::of(dip), self.band)? != Sign::Zero {
            return Ok(false);
        }
        // The first `b` at which `lean·b + bend·b²/2` is the gap.
        let root = (wall.lean.powi(2) + two * bend * gap).max(zero).sqrt();
        let out = two * gap / (wall.lean + root);
        let lowest = zero - wall.sinks * out / leaves;
        for along in [lowest, lowest + beside, lowest - beside] {
            // Off the edge there, which has bent from its tangent.
            let edge = self.tangent.dir() * along + self.tangent.bend() * (along.powi(2) / two);
            let d = edge + wall.into * out;
            let x = wall.sheet.point_out(d).ok_or(AttemptEnd::Unread)?;
            places.push((x, d.norm()));
        }
        let near = self.radius().length() * T::from_f64(0.25);
        let mut parts = near;
        for (x, out) in places {
            let (_, off) = self.floor.nearest(x).ok_or(AttemptEnd::Unread)?;
            parts = parts.min(near - out).min(off - gap / two);
        }
        Ok(decide(CensusRead::TouchWallParts, Margin::of(parts), self.band)? == Sign::Positive)
    }

    fn curve(&self) -> Option<&geom_brep::EdgeCurve<T>> {
        self.body.edge(self.edge)?.certified()
    }

    /// The touch's parameter on the edge.
    fn param(&self, curve: &geom_brep::EdgeCurve<T>) -> T {
        match self.tangent {
            curved::EdgeTangent::Curved { t, .. } => t,
            curved::EdgeTangent::Straight(_) => {
                let (from, _) = curve.params();
                let (start, d) = (curve.carrier().eval(from), curve.carrier().deriv(from));
                from + (self.floor.at - start).dot(d) / d.norm_squared()
            }
        }
    }

    /// The least radius of curvature of the edge, its walls and the face.
    fn radius(&self) -> Lever<T> {
        let [a, b] = &self.walls;
        let arm = a.sheet.arm().min(b.sheet.arm()).min(self.floor.arm());
        let arm = Lever::session_box().min(arm);
        match (self.tangent, self.curve()) {
            (curved::EdgeTangent::Curved { t, .. }, Some(curve)) => {
                geom_brep::within_carrier_bend(arm, curve.carrier(), t)
            }
            _ => arm,
        }
    }

    /// **Whether a point of the edge or of a wall is behind the face, at a point
    /// that both are known to have**: past the band behind the face's carrier,
    /// inside the wall, and over the inside of the face.
    ///
    /// The points are on the edge part of the way to either end of it, and
    /// straight off it on each wall, a quarter of the least radius of curvature
    /// out at the most; and on a wall also where the second order has it deepest.
    fn crosses(&self) -> bool {
        let near = self.radius().length() * T::from_f64(0.25);
        let mut points = vec![];
        if let Some(curve) = self.curve() {
            let (at, (from, to)) = (self.param(curve), curve.params());
            for end in [from, to] {
                let whole = (curve.carrier().eval(end) - self.floor.at).norm();
                let part = near / whole.max(near * T::from_f64(2.0));
                points.push((None, curve.carrier().eval(at + (end - at) * part)));
            }
        }
        for wall in &self.walls {
            let zero = T::zero();
            let bend = wall.turns.max(T::from_f64(f64::MIN_POSITIVE));
            let deepest = ((zero - wall.lean).max(zero) / bend).min(near);
            let part = |part| near * T::from_f64(part);
            for out in [near, part(0.25), part(0.0625), deepest] {
                let x = wall.sheet.point_out(wall.into * out);
                points.extend(x.map(|x| (Some(wall.sheet.key), x)));
            }
        }
        let behind = |(wall, x): (Option<FaceKey>, Point3<T>)| {
            let (foot, off) = self.floor.nearest(x).ok_or(AttemptEnd::Unread)?;
            if decide(CensusRead::TouchWallSinks, Margin::of(off), self.band)? != Sign::Negative {
                return Ok(false);
            }
            let inside = |f, x| crate::cover::inside_face(self.body, f, x, self.band);
            Ok(wall.is_none_or(|w| inside(w, x)) && inside(self.floor.key, foot))
        };
        any_says(CensusRead::TouchWallsCross, Sign::Positive, points, behind)
    }
}
