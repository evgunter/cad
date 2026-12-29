//! **An edge touching a face at a point inside both, read by its walls**
//! ([`walls_over`]): the second reading of [`TouchSite::EdgeAtFace`], for the
//! touches that the two links leave open. The argument for each verdict is in
//! `crates/topo/src/link/README.md`, *An edge touching a face*.
//!
//! [`TouchSite::EdgeAtFace`]: super::TouchSite::EdgeAtFace

use geom::{Surface, SurfaceJet};
use geom_core::k_stats::decide;
use geom_core::{Band, Lever, Margin, Point3, Real, Sign, Vec3};

use super::{
    CensusRead, CurvedUnread, Geo, TouchSides, TouchUnread, WedgeRefusal, curved, curved_edge_at,
    line_edge_at, rest_read, strictly_inside, wedge,
};
use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey};

/// **A face's sheet at a point of it, to second order.**
struct Sheet<'a, T: Real> {
    surface: &'a Surface<T>,
    /// A spline face's jet at its chart's image of the point.
    jet: Option<SurfaceJet<T>>,
    sense: geom_brep::FaceSense,
    outward: Vec3<T>,
    at: Point3<T>,
}

impl<T: super::Decide> Sheet<'_, T> {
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

    /// [`Self::falls`]'s bilinear form.
    fn falls_between(&self, a: Vec3<T>, b: Vec3<T>) -> T {
        (self.falls(a + b) - self.falls(a - b)) * T::from_f64(0.25)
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
}

/// How one wall of the edge leaves the face ([`wall_over`]).
enum Over {
    /// No deeper in the face's material than the zero band.
    Clear,
    /// Into it.
    Behind,
}

/// **The sides of an edge touching a face**, read at `p`, the point where
/// `edge` is tangent to `face` inside both, by the edge's bend and its two
/// walls to second order.
///
/// A crossing where the edge bends into the face's material, where the
/// direction straight behind the face lies strictly inside the edge's wedge,
/// or where a wall dips behind the face. A rest where none does. The rest
/// hold wherever the two carriers' second order does, so where it ties the
/// carriers are asked whole ([`one_closed_side`]).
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
            surface,
            jet: None,
            sense,
            outward: geom_brep::implicit_outward_normal(surface, sense, p).vec(),
            at: p,
        }
    };
    let n = floor.outward;

    // The edge's own height over the face: `leaves·τ²/2` at `τ` along it.
    let tangent = curved::edge_tangent_at(body, edge, p, band)
        .map_err(super::EdgeUnread::touch)?
        .ok_or(TouchUnread::OffInterior)?;
    let (t, bend) = (tangent.dir(), tangent.bend());
    let leaves = bend.dot(n) + floor.falls(t);
    // That it rises is read over a radius of curvature, which a shorter edge
    // rises over no less surely, and that it sinks over a run the edge has.
    let curve = body.edge(edge).and_then(|e| e.certified());
    let curve = curve.ok_or(unreadable)?;
    let within = |extent| match tangent {
        curved::EdgeTangent::Curved { t, .. } => {
            geom_brep::within_carrier_bend(extent, curve.carrier(), t)
        }
        curved::EdgeTangent::Straight(_) => extent,
    };
    let arm = within(Lever::session_box()).min(floor.arm());
    let rises = decide(
        CensusRead::TouchEdgeRises,
        Margin::sagitta(leaves, arm),
        band,
    );
    if rises.ok() != Some(Sign::Positive) {
        let (t0, t1) = curve.params();
        let run = within(geom_brep::edge_extent_inf(curve.carrier(), t0, t1)).min(floor.arm());
        let sinks = decide(
            CensusRead::TouchEdgeSinks,
            Margin::sagitta(leaves, run),
            band,
        );
        return match sinks {
            Ok(Sign::Negative) => Ok(false),
            Ok(Sign::Zero | Sign::Positive) | Err(_) => Err(TouchUnread::InBand),
        };
    }

    let e = match (geo.line_edge(edge), tangent) {
        (Some(line), _) => line_edge_at(body, line, p),
        (None, curved::EdgeTangent::Curved { t, .. }) => {
            curved_edge_at(body, edge, t).map_err(refused)?
        }
        (None, curved::EdgeTangent::Straight(_)) => return Err(unreadable),
    };
    let w = wedge(body, &e, p, band).map_err(refused)?;
    let mut unread = None;
    match strictly_inside(&w, -n, band) {
        Ok(true) => return Ok(false),
        Ok(false) => {}
        Err(why) => unread = Some(refused(why)),
    }
    let walls = [
        (e.f_plus, w.own, w.axis.cross(w.own), e.charts[0]),
        (e.f_minus, w.next, w.next.cross(w.axis), e.charts[1]),
    ];
    for (key, into, outward, chart) in walls {
        let (surface, sense) = surface(key)?;
        let jet = match (surface.spline_chart(), chart) {
            (None, _) => None,
            (Some(net), Some((u, v))) => Some(net.ders(u, v)),
            (Some(_), None) => return Err(unreadable),
        };
        let wall = Sheet {
            surface,
            jet,
            sense,
            outward,
            at: p,
        };
        match wall_over(body, (key, &wall, into), (face, &floor), (t, leaves), band) {
            Ok(Over::Clear) => {}
            Ok(Over::Behind) => return Ok(false),
            Err(why) => unread = unread.or(Some(why)),
        }
    }
    unread.map_or(Ok(true), Err)
}

/// A wedge's refusal, as a touch's.
fn refused(why: WedgeRefusal) -> TouchUnread {
    match why {
        WedgeRefusal::Inside(_) | WedgeRefusal::Undecided(_) => TouchUnread::InBand,
        WedgeRefusal::Unread(_, why) => why,
    }
}

/// **Whether a wall of the edge dips behind the face**, `into` its unit
/// direction off the edge at the touch, `t` the edge's, and `leaves` how fast
/// the edge itself rises off the face, decided positive.
///
/// The wall stands over the face by `lean·b + sinks·τb + turns·b²/2 +
/// leaves·τ²/2` at `b` off the edge and `τ` along it, to second order. Its
/// least over `τ` is `lean·b + bend·b²/2`, `bend = turns − sinks²/leaves`,
/// and that is what is read over `b` from the edge to `run`, a length that
/// neither face runs past and no longer than the tighter of their radii of
/// curvature. A wall steep to the face is not held to the face's own run.
///
/// *Clear* is read at `run` from above, and by the least over `τ` wherever it
/// falls, so a shorter face only keeps clearer. *Behind* is read straight off
/// the edge, no farther than either face is known to reach, so a deeper one
/// only sinks deeper. Anything between is in band.
fn wall_over<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (wall_key, wall, into): (FaceKey, &Sheet<'_, T>, Vec3<T>),
    (face_key, face): (FaceKey, &Sheet<'_, T>),
    (t, leaves): (Vec3<T>, T),
    band: Band,
) -> Result<Over, TouchUnread> {
    let zero = T::zero();
    let half = T::from_f64(0.5);
    let n = face.outward;
    let lean = into.dot(n);
    let faces = wall.outward.dot(n);
    let below = into - n * lean;
    let turns = face.falls(below) - faces * wall.falls(into);
    let sinks = face.falls_between(t, below) - faces * wall.falls_between(t, into);
    let bend = turns - sinks.powi(2) / leaves;
    let arm = Lever::session_box().min(wall.arm()).min(face.arm());
    // The face's own run bounds the wall's where the wall runs along it. A
    // wall that stands steeply off the face, at more than 60 degrees, passes
    // over little of it, and is not held to its run; between 45 and 60 the
    // hold is let go of evenly, so no branch rests on the angle.
    let along = below.norm_squared();
    let steep = (T::from_f64(2.0) - along * T::from_f64(4.0))
        .max(zero)
        .min(T::one());
    let over_face = |run: T| run / along.max(T::from_f64(0.25)) + steep * arm.length();

    // From above, for a clear wall.
    let cover = |f: FaceKey| crate::cover::face_cover(body, f, band).ok();
    // cover-reader: examines — a run from above reads a wall clear only where it dips nowhere over it, so a looser cover never makes one
    let arm = cover(wall_key).map_or(arm, |c| {
        geom_brep::extent::cover_run_from(&c, wall.at, into).min(arm)
    });
    let run = cover(face_key).map_or(arm.length(), |c| {
        let run = geom_brep::extent::cover_run_from(&c, wall.at, below);
        over_face(run.length()).min(arm.length())
    });
    // No margin here says a crossing: one is read below, within what both
    // faces reach.
    let sign = |read, margin| decide(read, margin, band).ok();
    let turned = sign(
        CensusRead::TouchWallBends,
        Margin::of(bend * run.powi(2) * half),
    );
    let leans = (turned != Some(Sign::Positive))
        .then(|| sign(CensusRead::TouchWallLeans, Margin::of(lean * run)))
        .flatten();
    let clear = match turned {
        // It dips by `lean²/(2·bend)` and no more, and by no more than it
        // leans over the run.
        Some(Sign::Positive) => {
            let dip = lean.min(zero);
            let deepest = (dip.powi(2) / bend * half).min(-dip * run);
            sign(CensusRead::TouchWallDips, Margin::of(deepest)) == Some(Sign::Zero)
        }
        // It turns back, or its bend is too slight to say. It is clear where
        // it first parts from the face: by `lean²/(2·|bend|)`, or by half its
        // lean over the run where it is still parting there.
        Some(Sign::Negative) => {
            let rise = lean.max(zero);
            let parts = (rise.powi(2) / -bend * half).min(rise * run * half);
            sign(CensusRead::TouchWallParts, Margin::of(parts)) == Some(Sign::Positive)
        }
        Some(Sign::Zero) | None => leans == Some(Sign::Positive),
    };
    let tied = turned != Some(Sign::Negative) && leans == Some(Sign::Zero);
    if clear || tied && one_closed_side(body, (wall_key, wall), (face_key, face), arm, band) {
        return Ok(Over::Clear);
    }

    // From below, for a wall that dips.
    let reach = |f: FaceKey, d| crate::cover::boundary_support_below(body, f, wall.at, d);
    let (Some(own), Some(other)) = (reach(wall_key, into), reach(face_key, below)) else {
        return Err(TouchUnread::InBand);
    };
    let reach = own
        .min(over_face(other))
        .min(arm.length() * T::from_f64(0.25));
    // At the reach's end, and where a wall that leans in and bends up is
    // deepest, `|lean|/turns` off the edge: the lower of the two points. The
    // least divisor keeps a wall that does neither from dividing by zero.
    let stands = |b: T| lean * b + turns * b.powi(2) * half;
    let down = -lean.min(zero);
    let up = turns.max(zero) * reach;
    let least = T::from_f64(f64::MIN_POSITIVE);
    let deepest = reach * (down / down.max(up).max(least));
    let height = Margin::of(stands(reach).min(stands(deepest)));
    match decide(CensusRead::TouchWallSinks, height, band) {
        Ok(Sign::Negative) => Ok(Over::Behind),
        Ok(Sign::Zero | Sign::Positive) | Err(_) => Err(TouchUnread::InBand),
    }
}

/// **Whether the wall keeps to one closed side of the face's carrier**, of
/// two that are tangent at the touch, where their second order says nothing
/// along the wall. It is asked of a wall that faces the face there: one that
/// faces the same way has material straight behind the face beside it, which
/// the edge's wedge or its other wall says. What does say it is that
///
/// - their common tangent plane has the material of each behind its own side,
///   both being convex; or
/// - the two carriers are tangent along a line or a circle, and so meet
///   nowhere else, each in one closed side of the other. The edge is on the
///   wall and rises off the face, so that side is the empty one.
fn one_closed_side<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (wall_key, wall): (FaceKey, &Sheet<'_, T>),
    (face_key, face): (FaceKey, &Sheet<'_, T>),
    arm: Lever<T>,
    band: Band,
) -> bool {
    use geom_brep::{CoaxialRead, tangent_curve};
    wall.is_convex() && face.is_convex()
        || crate::tangent_line::at_rest(body, [wall_key, face_key], band).is_some()
        || matches!(
            tangent_curve(wall.surface, face.surface, arm, band),
            Ok(CoaxialRead::Along(_))
        )
}
