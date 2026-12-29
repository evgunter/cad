//! **An edge touching a face at a point inside both, read by its walls**
//! ([`walls_over`]): the first reading of [`TouchSite::EdgeAtFace`], before the
//! two links there. The argument for each verdict is in
//! `crates/topo/src/link/README.md`, *An edge touching a face*.
//!
//! [`TouchSite::EdgeAtFace`]: super::TouchSite::EdgeAtFace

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

/// **The sides of an edge touching a face**, read at `p`, the point where
/// `edge` is tangent to `face` inside both, by the edge's bend and its two
/// walls to second order.
///
/// A crossing where the edge bends into the face's material, where the
/// direction straight behind the face lies strictly inside the edge's wedge,
/// or where a wall dips behind the face. A rest where none does. The rest
/// hold wherever the two carriers' second order does, and where that says
/// nothing the carriers are asked whole ([`one_closed_side`]).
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
    let (t0, t1) = curve.params();
    let run = geom_brep::edge_extent_inf(curve.carrier(), t0, t1);
    let reads = [
        (
            CensusRead::TouchEdgeRises,
            Lever::session_box(),
            Sign::Positive,
        ),
        (CensusRead::TouchEdgeSinks, run, Sign::Negative),
    ];
    let stands = in_turn(
        CensusRead::TouchEdgeStands,
        reads,
        |(name, extent, says)| {
            let arm = within(extent).min(floor.arm());
            let sign = decide(name, Margin::sagitta(leaves, arm), band)?;
            Ok((sign == says).then_some(sign))
        },
    );
    if stands? != Sign::Positive {
        return Ok(false);
    }

    let e = match (geo.line_edge(edge), tangent) {
        (Some(line), _) => line_edge_at(body, line, p),
        (None, curved::EdgeTangent::Curved { t, .. }) => {
            curved_edge_at(body, edge, t).map_err(refused)?
        }
        (None, curved::EdgeTangent::Straight(_)) => return Err(unreadable),
    };
    let w = wedge(body, &e, p, band).map_err(refused)?;
    let sheets = [
        (e.f_plus, w.own, w.axis.cross(w.own), e.charts[0]),
        (e.f_minus, w.next, w.next.cross(w.axis), e.charts[1]),
    ];
    let mut walls = Vec::with_capacity(sheets.len());
    for (key, into, outward, chart) in sheets {
        let (surface, sense) = surface(key)?;
        let jet = match (surface.spline_chart(), chart) {
            (None, _) => None,
            (Some(net), Some((u, v))) => Some(net.ders(u, v)),
            (Some(_), None) => return Err(unreadable),
        };
        let sheet = Sheet {
            surface,
            jet,
            sense,
            outward,
            at: p,
        };
        walls.push(Wall::of(
            body,
            (key, sheet, into),
            (face, &floor),
            (t, leaves),
            band,
        ));
    }

    // Any one of these is an overlap, whatever the others say.
    let behind = core::iter::once(None).chain(walls.iter().map(Some));
    let crosses = in_turn(CensusRead::TouchWallsCross, behind, |wall| {
        let crosses = match wall {
            None => strictly_inside(&w, -n, band).map_err(|_| AttemptEnd::Unread)?,
            Some(wall) => wall.is_behind(body, band)?,
        };
        Ok(crosses.then_some(Sign::Positive))
    });
    if crosses.is_ok() {
        return Ok(false);
    }
    // And a rest is all of them.
    if strictly_inside(&w, -n, band).map_err(refused)? {
        return Ok(false);
    }
    for wall in &walls {
        wall.is_clear(body, band)?;
    }
    Ok(true)
}

/// The first of `attempts` that answers `name` ([`k_stats::read_in_turn`]);
/// one with no sign for it leaves it to the next. In band where none does.
fn in_turn<I>(
    name: CensusRead,
    attempts: impl IntoIterator<Item = I>,
    mut attempt: impl FnMut(I) -> Result<Option<Sign>, AttemptEnd>,
) -> Result<Sign, TouchUnread> {
    let read = k_stats::read_in_turn(name, attempts, |item| {
        let sign = attempt(item).and_then(|sign| sign.ok_or(AttemptEnd::Unread));
        Ok::<_, core::convert::Infallible>(sign.map_err(|ending| Ended { ending, report: () }))
    });
    match read {
        Ok(answer) => answer.map_err(|_| TouchUnread::InBand),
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

/// **A wall of the edge over the face**, to second order at the touch.
///
/// `into` is the wall's unit direction off the edge, `t` the edge's own, and
/// `leaves` how fast the edge itself rises off the face, decided positive. The
/// wall stands over the face by `lean·b + sinks·τb + turns·b²/2 + leaves·τ²/2`
/// at `b` off the edge and `τ` along it. Its least over `τ` is
/// `lean·b + bend·b²/2`, `bend = turns − sinks²/leaves`.
struct Wall<'a, T: Real> {
    key: FaceKey,
    sheet: Sheet<'a, T>,
    face_key: FaceKey,
    face: &'a Sheet<'a, T>,
    into: Vec3<T>,
    /// The part of `into` in the face's tangent plane.
    below: Vec3<T>,
    lean: T,
    turns: T,
    bend: T,
    /// No longer than the wall runs along `into`, or the tighter radius of
    /// curvature of the two.
    arm: Lever<T>,
    /// The tighter radius of curvature of the two.
    radius: Lever<T>,
    /// A length off the edge that neither face runs past, and no longer than
    /// `arm`.
    run: T,
}

impl<'a, T: geom_brep::ScalarLanes> Wall<'a, T> {
    fn of(
        body: &Body<T>,
        (key, sheet, into): (FaceKey, Sheet<'a, T>, Vec3<T>),
        (face_key, face): (FaceKey, &'a Sheet<'a, T>),
        (t, leaves): (Vec3<T>, T),
        band: Band,
    ) -> Self {
        let n = face.outward;
        let lean = into.dot(n);
        let faces = sheet.outward.dot(n);
        let below = into - n * lean;
        let turns = face.falls(below) - faces * sheet.falls(into);
        let sinks = face.falls_between(t, below) - faces * sheet.falls_between(t, into);
        let bend = turns - sinks.powi(2) / leaves;
        let radius = Lever::session_box().min(sheet.arm()).min(face.arm());
        let cover = |f: FaceKey| crate::cover::face_cover(body, f, band).ok();
        // cover-reader: examines — a run from above reads a wall clear only where it dips nowhere over it, so a looser cover never makes one
        let arm = cover(key).map_or(radius, |c| {
            geom_brep::extent::cover_run_from(&c, sheet.at, into).min(radius)
        });
        let mut wall = Self {
            key,
            sheet,
            face_key,
            face,
            into,
            below,
            lean,
            turns,
            bend,
            arm,
            radius,
            run: arm.length(),
        };
        if let Some(c) = cover(face_key) {
            let run = geom_brep::extent::cover_run_from(&c, wall.sheet.at, below);
            wall.run = wall.over_face(run.length()).min(wall.run);
        }
        wall
    }

    /// How far off the edge the wall is over the face, which runs `run` along
    /// [`Self::below`], itself no unit vector. A wall that stands steeply off
    /// the face, at more than 60 degrees, passes over little of it, and is not
    /// held to its run; between 45 and 60 the hold is let go of evenly, so no
    /// branch rests on the angle.
    fn over_face(&self, run: T) -> T {
        let along = self.below.norm_squared();
        let steep = (T::from_f64(2.0) - along * T::from_f64(4.0))
            .max(T::zero())
            .min(T::one());
        run / along.max(T::from_f64(0.25)) + steep * self.arm.length()
    }

    /// `x·x/most(x, y)`, for `x` and `y` of no sign below zero: `x` where it is
    /// the greater, and zero where both are.
    fn capped(x: T, y: T) -> T {
        x * (x / x.max(y).max(T::from_f64(f64::MIN_POSITIVE)))
    }

    /// **That the wall goes no deeper into the face's material than the zero
    /// band**, by the first of four readings to say so. Each is read over a
    /// run from above and at the least over `τ`, so a shorter face keeps at
    /// least as clear. In band where none does: this is no crossing.
    fn is_clear(&self, body: &Body<T>, band: Band) -> Result<(), TouchUnread> {
        let zero = T::zero();
        let half = T::from_f64(0.5);
        let Self {
            lean, bend, run, ..
        } = *self;
        let fall = |bend: T| Margin::of(bend * run.powi(2) * half);
        let clear = |yes: bool| yes.then_some(Sign::Positive);
        in_turn(CensusRead::TouchWallClears, ClearBy::ALL, |by| match by {
            // It dips by `lean²/(2·bend)`, and by no more than it leans over
            // the run.
            ClearBy::BendingUp => {
                if decide(CensusRead::TouchWallBends, fall(bend), band)? != Sign::Positive {
                    return Ok(None);
                }
                let down = -lean.min(zero);
                let rise = bend.max(zero) * run * T::from_f64(2.0);
                let dip = Margin::of(Self::capped(down, rise) * run);
                let dips = decide(CensusRead::TouchWallDips, dip, band)?;
                Ok(clear(dips == Sign::Zero))
            }
            // By `lean²/(2·|bend|)` where it bends back within the run, and by
            // half its lean over the run where it does not.
            ClearBy::Parting => {
                let back = (-bend).max(zero) * run;
                let parts = Margin::of(Self::capped(lean.max(zero), back) * run * half);
                let parts = decide(CensusRead::TouchWallParts, parts, band)?;
                Ok(clear(parts == Sign::Positive))
            }
            // Each face strays from the tangent plane by `run²/(2·radius)` at
            // most, and by its lean and bend the wall dips no deeper.
            ClearBy::Short => {
                let down = (-lean).max(zero) * run + (-bend).max(zero) * run.powi(2) * half;
                let strays = Margin::of(down + run.powi(2) / self.radius.length());
                let dips = decide(CensusRead::TouchWallDips, strays, band)?;
                Ok(clear(dips == Sign::Zero))
            }
            ClearBy::OneSide => {
                let leans = decide(CensusRead::TouchWallLeans, Margin::of(lean * run), band)?;
                Ok(clear(
                    leans == Sign::Zero && self.one_closed_side(body, band),
                ))
            }
        })
        .map(|_| ())
    }

    /// **Whether the wall is behind the face at a point of it**, straight off
    /// the edge and no farther than either face is known to reach or a quarter
    /// of [`Self::arm`], so a wall that goes on only sinks deeper.
    fn is_behind(&self, body: &Body<T>, band: Band) -> Result<bool, AttemptEnd> {
        let zero = T::zero();
        let reach = |f: FaceKey, d| crate::cover::boundary_support_below(body, f, self.sheet.at, d);
        let own = reach(self.key, self.into).ok_or(AttemptEnd::Unread)?;
        let other = reach(self.face_key, self.below).ok_or(AttemptEnd::Unread)?;
        let reach = own
            .min(self.over_face(other))
            .min(self.arm.length() * T::from_f64(0.25));
        // At the reach's end, and where a wall that leans in and bends up is
        // deepest, `|lean|/turns` off the edge: the lower of the two points.
        let stands = |b: T| self.lean * b + self.turns * b.powi(2) * T::from_f64(0.5);
        let down = -self.lean.min(zero);
        let up = self.turns.max(zero) * reach;
        let deepest = reach * (down / down.max(up).max(T::from_f64(f64::MIN_POSITIVE)));
        let height = Margin::of(stands(reach).min(stands(deepest)));
        Ok(decide(CensusRead::TouchWallSinks, height, band)? == Sign::Negative)
    }

    /// **Whether the wall keeps to one closed side of the face's carrier**, of
    /// two that are tangent at the touch, whatever their second order says. It is asked of a wall that faces the face there: one that
    /// faces the same way has material straight behind the face beside it, which
    /// the edge's wedge or its other wall says. What does say it is that
    ///
    /// - their common tangent plane has the material of each behind its own side,
    ///   both being convex; or
    /// - the two carriers are tangent along a line or a circle, and so meet
    ///   nowhere else, each in one closed side of the other. The edge is on the
    ///   wall and rises off the face, so that side is the empty one.
    fn one_closed_side(&self, body: &Body<T>, band: Band) -> bool {
        use geom_brep::{CoaxialRead, tangent_curve};
        self.sheet.is_convex() && self.face.is_convex()
            || crate::tangent_line::at_rest(body, [self.key, self.face_key], band).is_some()
            || matches!(
                tangent_curve(self.sheet.surface, self.face.surface, self.arm, band),
                Ok(CoaxialRead::Along(_))
            )
    }
}

/// What reads a wall clear of the face ([`Wall::is_clear`]).
#[derive(Clone, Copy, Debug)]
enum ClearBy {
    /// It bends up off the face, and dips too little to matter before it does.
    BendingUp,
    /// It leans off the face, and parts from it before it bends back.
    Parting,
    /// It runs no farther than the two faces stay within the zero band of
    /// their tangent planes.
    Short,
    /// It lies along the face's tangent plane, and the whole carriers keep to
    /// one side of each other.
    OneSide,
}

impl ClearBy {
    const ALL: [Self; 4] = [Self::BendingUp, Self::Parting, Self::Short, Self::OneSide];
}
