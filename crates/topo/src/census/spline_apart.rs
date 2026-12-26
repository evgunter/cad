//! **Whether two spline faces stand apart in space**
//! ([`spline_faces_apart`]): the reading of [`super::one_carrier`] for two
//! faces of one spline carrier.
//!
//! A face's cover there is its whole carrier's control net, so two parts of
//! one wall have one cover and no direction parts them. Here each face is
//! read by the part of its wall that it covers: the net restricted to a
//! chart window that holds its region ([`Part`]). Two such nets that a
//! direction parts, past what each may be off by, part the two faces.
//!
//! **It reads where the faces are in space, and nothing of where they lie in
//! the chart**, so a carrier that crosses itself is read as any other: two
//! faces far apart in its chart may meet.
//!
//! *Not yet*: two faces that no plane parts are not shown apart, nor one
//! whose loop goes round a closed wall or is not read.

use geom_core::k_stats::{AttemptEnd, Ended, Unanswered, answered, read_in_turn};
use geom_core::scalar_map::Reads;
use geom_core::{Band, Bounds, CertifiedBounds, Interval, Margin, Point3, Real, Sign, Vec3};

use super::one_carrier::OneCarrierRead;
use crate::body::Body;
use crate::entity::FaceKey;
use crate::live::BoundaryMember;
use crate::validate::decide;

/// How many planes across each face's edges are tried as directions.
const PLANES: usize = 4;

/// The middle of `x`, which only aims a direction; `None` where it has no
/// ends.
fn middle(x: Interval) -> Option<f64> {
    let ends = x.ends()?;
    Some(0.5 * (ends.lo() + ends.hi()))
}

/// The part of its wall a face covers: the control points of the wall's net
/// restricted to a window that holds the face's region, and how far the face
/// may lie off their hull.
struct Part {
    net: Vec<Point3<Interval>>,
    allowance: Interval,
    /// About the middle of the net: it only aims a direction.
    centre: Point3<f64>,
}

impl Part {
    /// `face`'s part, or `None` where its region is not shown to lie in the
    /// window of its loops.
    ///
    /// **The window holds the region** where every loop closes in the chart,
    /// every stored image is read, and at least one side of the sheet is a
    /// true edge ([`has_an_edge`]). Without a true side the wall is closed
    /// both ways, and a loop that closes in the chart could bound what is
    /// outside it as well as what is inside. With one, the region is bounded
    /// by its loops within the sheet, so it lies in the hull of their images,
    /// a complement's outer loop being one of them.
    ///
    /// The allowance is what each stored image may be off its edge by, and
    /// the way from the sheet's end to where an image runs past it, at the
    /// sheet's greatest speed.
    fn of<T: geom_brep::ScalarLanes + CertifiedBounds>(
        body: &Body<T>,
        face: FaceKey,
        band: Band,
    ) -> Option<Self> {
        let view = body.proven_face(face);
        let net = (view.surface().ok()?.spline_chart()?).read_brackets_whole()?;
        let loops = crate::cover::closed_loops(body, face)?;
        if !has_an_edge(&net, band) {
            return None;
        }
        let mut window: Option<geom_brep::ChartWindow<Interval>> = None;
        for step in loops.iter().flat_map(|lp| &lp.steps) {
            let ((t0, t1), image, _) = step.as_ref()?;
            let read = match image.read_brackets_whole()? {
                Some(own) => own,
                None => geom_brep::Pcurve::General(image.net()?.read_brackets_whole()?),
            };
            let (t0, t1) = (Interval::from_certified(*t0), Interval::from_certified(*t1));
            let own = read.chart_box(t0, t1);
            window = Some(window.map_or(own, |held| held.hull(own)));
        }
        let window = window?;
        let mut allowance = Interval::zero();
        for (_, members, _) in view.boundary_by_loop() {
            for member in members {
                if let BoundaryMember::Edge { he, .. } = member {
                    let row = body.pcurve(he)?.certificate();
                    allowance = allowance
                        .max(Interval::from_bounds(row.envelope, row.envelope))
                        .max(Interval::from_certified(row.max_residual));
                }
            }
        }
        // The window's meet with the sheet along one axis, and how far past
        // the sheet's ends the window runs, in metres.
        let clip = |(lo, hi): (Interval, Interval), (d0, d1): (Interval, Interval), speed| {
            let (lo, hi) = (lo.ends()?.lo(), hi.ends()?.hi());
            let (d0, d1) = (d0.ends()?.hi(), d1.ends()?.lo());
            let at = |x: f64| Interval::from_bounds(x, x);
            let past = (at(d0) - at(lo)).max(at(hi) - at(d1)).max(Interval::zero());
            let kept = (lo.max(d0), hi.min(d1));
            (kept.0 <= kept.1).then_some((kept, past * speed))
        };
        let (su, sv) = net.stretch_sup();
        let (u, past_u) = clip(
            (window.u_min, window.u_max),
            net.knot_values_u().domain(),
            su.get(),
        )?;
        let (v, past_v) = clip(
            (window.v_min, window.v_max),
            net.knot_values_v().domain(),
            sv.get(),
        )?;
        let net = net.rect_net(u, v)?;
        let along = |read: fn(&Point3<Interval>) -> Interval| {
            let mids: Vec<f64> = net.iter().map(|p| middle(read(p))).collect::<Option<_>>()?;
            let lo = mids.iter().copied().reduce(f64::min)?;
            let hi = mids.iter().copied().reduce(f64::max)?;
            Some(0.5 * (lo + hi))
        };
        let centre = Point3::new(along(|p| p.x)?, along(|p| p.y)?, along(|p| p.z)?);
        Some(Self {
            net,
            allowance: allowance + past_u + past_v,
            centre,
        })
    }

    /// The part's range along `n`, whatever its length; `None` where a
    /// reading has no ends.
    fn range(&self, n: Vec3<Interval>) -> Option<(f64, f64)> {
        self.net
            .iter()
            .map(|x| (*x - Point3::origin()).dot(n).ends())
            .try_fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), read| {
                let read = read?;
                Some((lo.min(read.lo()), hi.max(read.hi())))
            })
    }
}

/// **Whether some side of the sheet is a true edge**: the side is no point,
/// and the side across from it is another curve. A side is no point where two
/// of its control points differ, and two sides are not one curve run alike
/// where a corner of one is not the other's. A wall whose sides differ
/// elsewhere alone is answered as one with no edge.
fn has_an_edge(net: &geom::NurbsSurface<Interval>, band: Band) -> bool {
    let (nu, nv) = net.control_counts();
    let at = |iu: usize, iv: usize| net.control()[iu * nv + iv];
    let widest =
        |reads: &mut dyn Iterator<Item = Interval>| reads.fold(Interval::zero(), |x, y| x.max(y));
    // How far a side's control points spread from its first.
    let row = |iv: usize| widest(&mut (1..nu).map(|iu| (at(iu, iv) - at(0, iv)).norm()));
    let column = |iu: usize| widest(&mut (1..nv).map(|iv| (at(iu, iv) - at(iu, 0)).norm()));
    let across_v = widest(
        &mut [0, nu - 1]
            .into_iter()
            .map(|iu| (at(iu, 0) - at(iu, nv - 1)).norm()),
    );
    let across_u = widest(
        &mut [0, nv - 1]
            .into_iter()
            .map(|iv| (at(0, iv) - at(nu - 1, iv)).norm()),
    );
    let edge =
        (across_v.min(row(0).max(row(nv - 1)))).max(across_u.min(column(0).max(column(nu - 1))));
    matches!(
        decide(OneCarrierRead::SheetEdge, Margin::of(edge), band),
        Ok(Sign::Positive)
    )
}

/// The normals of the planes across `face`'s edges, the first [`PLANES`] of
/// them: a cut's own among them, which is what most often parts two pieces
/// of one wall.
fn normals<T: geom_brep::ScalarLanes + CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
) -> impl Iterator<Item = Vec3<f64>> {
    body.proven_face(face)
        .boundary_by_loop()
        .flat_map(|(_, members, _)| members)
        .filter_map(|member| {
            let BoundaryMember::Edge { he, .. } = member else {
                return None;
            };
            let across = body.face_of_half_edge(body.mate(he)?)?;
            let geom::Surface::Plane { frame } = body.proven_face(across).surface().ok()? else {
                return None;
            };
            let mid = |x: T| middle(Interval::from_certified(x));
            let n = frame.axis();
            Some(Vec3::new(mid(n.x)?, mid(n.y)?, mid(n.z)?))
        })
        .take(PLANES)
}

/// **Whether two spline faces are shown apart**: the parts of their walls
/// they cover ([`Part`]) are parted along a direction, by a gap decided
/// positive once both allowances are taken off it. That is past the band's
/// escalation width, as every gap that parts two faces is
/// ([`crate::separating`]).
///
/// A direction is a candidate alone, and which are tried decides only what
/// is shown: the normals of up to [`PLANES`] planes beside each face, and the
/// line between the two parts' middles. They are one question, tried in turn.
pub(crate) fn spline_faces_apart<T: geom_brep::ScalarLanes + CertifiedBounds>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    band: Band,
) -> bool {
    let (Some(p), Some(q)) = (Part::of(a, fa, band), Part::of(b, fb, band)) else {
        return false;
    };
    let directions = normals(a, fa)
        .chain(normals(b, fb))
        .chain(core::iter::once(q.centre - p.centre));
    let gap = |direction: Vec3<f64>| {
        let at = |x: f64| Interval::from_bounds(x, x);
        let n = Vec3::new(at(direction.x), at(direction.y), at(direction.z));
        let ((p_lo, p_hi), (q_lo, q_hi)) = (p.range(n)?, q.range(n)?);
        let between = (at(q_lo) - at(p_hi)).max(at(p_lo) - at(q_hi));
        let gap = between / n.norm() - p.allowance - q.allowance;
        gap.ends().map(|_| gap)
    };
    let read = read_in_turn(OneCarrierRead::NetsApart, directions, |direction| {
        let parts = gap(direction).is_some_and(|gap| {
            matches!(
                decide(OneCarrierRead::NetGap, Margin::of(gap), band),
                Ok(Sign::Positive)
            )
        });
        Ok::<_, core::convert::Infallible>(if parts {
            Ok(Sign::Positive)
        } else {
            Err(Ended {
                ending: AttemptEnd::Unread,
                report: (),
            })
        })
    });
    match read {
        Ok(Ok(_)) => true,
        // reader_door: door — the question's own escalation is on the record, and the caller reads the pair on
        Ok(Err(Unanswered::Escalated { .. })) => false,
        // reader_door: door — no direction tried parts the two: that answer is recorded here
        Ok(Err(Unanswered::Unrecorded { .. })) => {
            answered(OneCarrierRead::NetsApart, Sign::Negative);
            false
        }
        Err(never) => match never {},
    }
}
