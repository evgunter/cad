//! **Whether two faces, one or both on a spline, stand apart in space**
//! ([`spline_faces_apart`]): the reading of [`mod@super::one_carrier`] for two
//! faces of one spline carrier, and of [`super::joined_rest`] for a pair that
//! Door 1 has no reading of.
//!
//! A face's cover there is its whole carrier's control net, so two parts of
//! one wall have one cover and no direction parts them. Here each face is
//! read by the part of its wall that it covers: the net restricted to a
//! chart window that holds its region ([`Part`]). Two such nets that a
//! direction parts, past what each may be off by, part the two faces. A face
//! on any other kind of carrier is read by its cover ([`Hull::Cover`]).
//!
//! **It reads where the faces are in space, and nothing of where they lie in
//! the chart**, so a carrier that crosses itself is read as any other: two
//! faces far apart in its chart may meet.
//!
//! *Not yet*: two faces that no plane parts are not shown apart, nor one
//! whose loop goes round a closed wall or is not read.

use geom_core::k_stats::{AttemptEnd, Ended, Unanswered, answered, read_in_turn};
use geom_core::scalar_map::Reads;
use geom_core::{Band, Bounds, Certifies, Interval, Margin, Point3, Real, Sign, Vec3, mid_param};

use super::one_carrier::OneCarrierRead;
use crate::body::Body;
use crate::entity::FaceKey;
use crate::live::BoundaryMember;
use crate::validate::decide;

/// How many planes across each face's edges are tried as directions.
// work-bound: cap — two faces that only a further plane parts are not shown apart, and the
// caller's reading of the pair stands
const PLANES: usize = 4;

/// The part of the band's zero width within which an image's run past its
/// sheet's end is metered at any bound on the sheet's speed ([`Part::of`]).
const ROUNDING: f64 = 1.0 / 1024.0;

/// The middle of `x`, which only aims a direction; `None` where it has no
/// ends.
fn middle(x: Interval) -> Option<f64> {
    let ends = x.ends()?;
    Some(mid_param(ends.lo(), ends.hi()))
}

/// The part of its wall a face covers: the control points of the wall's net
/// restricted to a window that holds the face's region, and how far the face
/// may lie off their hull.
struct Part {
    net: Vec<Point3<Interval>>,
    allowance: Interval,
    /// How far from none the sheet's truest edge is ([`true_edge`]).
    edge: Interval,
    /// About the middle of the net: it only aims a direction.
    centre: Point3<f64>,
}

impl Part {
    /// `face`'s part, or `None` where its region is not shown to lie in the
    /// window of its loops.
    ///
    /// **The window holds the region** where every loop closes in the chart,
    /// every stored image is read, and at least one side of the sheet is a
    /// true edge ([`Self::edge`], which [`spline_faces_apart`] decides with
    /// the gap). Without a true side the wall is closed
    /// both ways, and a loop that closes in the chart could bound what is
    /// outside it as well as what is inside. With one, the region is bounded
    /// by its loops within the sheet, so it lies in the hull of their images,
    /// a complement's outer loop being one of them.
    ///
    /// The allowance is the zero width of `band`, within which each stored
    /// image was decided to lie on its edge ([`crate::cover::RowAllowance`]'s
    /// width, on the same terms), and the way from the sheet's end to where
    /// an image runs past it, at the sheet's greatest speed.
    fn of<T: geom_brep::ScalarLanes + Certifies>(
        body: &Body<T>,
        face: FaceKey,
        band: Band,
    ) -> Option<Self> {
        let view = body.proven_face(face);
        let net = (view.surface().ok()?.spline_chart()?).structure_brackets()?;
        let loops = crate::cover::closed_loops(body, face)?;
        let edge = true_edge(&net);
        let mut window: Option<geom_brep::ChartWindow<Interval>> = None;
        for step in loops.iter().flat_map(|lp| &lp.steps) {
            let ((t0, t1), image, _) = step.as_ref()?;
            let read = match image.structure_brackets()? {
                Some(own) => own,
                None => geom_brep::Pcurve::General(image.net()?.structure_brackets()?),
            };
            let (t0, t1) = (t0.structure_brackets()?, t1.structure_brackets()?);
            let own = read.chart_box(t0, t1);
            window = Some(window.map_or(own, |held| held.hull(own)));
        }
        let window = window?;
        // The window's meet with the sheet along one axis, and how far past
        // the sheet's ends the window runs, in chart units.
        let clip = |(lo, hi): (Interval, Interval), (d0, d1): (Interval, Interval)| {
            let (lo, hi) = (lo.ends()?.lo(), hi.ends()?.hi());
            let (d0, d1) = (d0.ends()?.hi(), d1.ends()?.lo());
            let at = |x: f64| Interval::from_bounds(x, x);
            let past = (at(d0) - at(lo)).max(at(hi) - at(d1)).max(Interval::zero());
            let kept = (lo.max(d0), hi.min(d1));
            (kept.0 <= kept.1).then_some((kept, past))
        };
        let (u, past_u) = clip((window.u_min, window.u_max), net.knot_values_u().domain())?;
        let (v, past_v) = clip((window.v_min, window.v_max), net.knot_values_v().domain())?;
        let zero = band.zero_width().at::<Interval>();
        let past = |(su, sv): (geom_core::SupSpeed<Interval>, geom_core::SupSpeed<Interval>)| {
            past_u * su.get() + past_v * sv.get()
        };
        // An image runs past the sheet's end by its rounding as a rule, and
        // then any bound on the speed will do. The sheet's own, which forms
        // a product a knot cell, is asked where a looser one would show in
        // the allowance.
        let rounding = past(net.stretch_sup_of_net());
        let slight = rounding.ends().zip(zero.ends());
        let past = match slight {
            Some((run, zero)) if run.hi() <= zero.lo() * ROUNDING => rounding,
            _ => past(net.stretch_sup()),
        };
        let net = net.rect_net(u, v)?;
        let along = |read: fn(&Point3<Interval>) -> Interval| {
            let mids: Vec<f64> = net.iter().map(|p| middle(read(p))).collect::<Option<_>>()?;
            let lo = mids.iter().copied().reduce(f64::min)?;
            let hi = mids.iter().copied().reduce(f64::max)?;
            Some(mid_param(lo, hi))
        };
        let centre = Point3::new(along(|p| p.x)?, along(|p| p.y)?, along(|p| p.z)?);
        Some(Self {
            net,
            allowance: zero + past,
            edge,
            centre,
        })
    }

    /// The part's range along `n` from `from`, whatever `n`'s length; `None`
    /// where a reading has no ends.
    fn range(&self, from: Point3<Interval>, n: Vec3<Interval>) -> Option<(f64, f64)> {
        self.net.iter().map(|x| (*x - from).dot(n).ends()).try_fold(
            (f64::INFINITY, f64::NEG_INFINITY),
            |(lo, hi), read| {
                let read = read?;
                Some((lo.min(read.lo()), hi.max(read.hi())))
            },
        )
    }
}

/// Whether `face`'s carrier is a spline.
pub(super) fn on_spline<T: Real>(body: &Body<T>, face: FaceKey) -> bool {
    (body.proven_face(face).surface()).is_ok_and(|s| s.spline_chart().is_some())
}

/// What holds a face, to be read along a direction.
enum Hull<T: Real> {
    /// A spline face's part of its wall.
    Part(Part),
    /// Any other face's cover ([`crate::cover::face_cover`]), and how far the
    /// face may stand past what is read off it: its own error
    /// ([`super::face_pair::face_own_error`]), or the sweep's pad for a kind
    /// of which that is not derived.
    Cover(geom::cover::Cover<T>, f64),
}

impl<T: geom_brep::ScalarLanes + Certifies> Hull<T> {
    /// What holds `face`, or `None` where nothing is shown to.
    fn of(body: &Body<T>, face: FaceKey, band: Band) -> Option<Self> {
        if on_spline(body, face) {
            return Part::of(body, face, band).map(Self::Part);
        }
        // cover-reader: refuses — the cover's range along a direction is taken from the gap to a spline face's net: a looser cover leaves the two faces not shown apart
        let cover = crate::cover::face_cover(body, face, band).ok()?;
        let own = super::face_pair::face_own_error(body, face, band);
        let pad = own.map_or_else(|| crate::boxes::sweep_pad(band), geom_core::BandWidth::get);
        Some(Self::Cover(cover, pad))
    }

    /// How far the face may lie off what holds it.
    fn allowance(&self) -> Interval {
        match self {
            Self::Part(part) => part.allowance,
            &Self::Cover(_, pad) => Interval::from_bounds(pad, pad),
        }
    }

    /// `gap`, or a part's true edge where that is the lesser: both are past
    /// the band where the least of them is.
    fn with_edge(&self, gap: Interval) -> Interval {
        match self {
            Self::Part(part) => gap.min(part.edge),
            Self::Cover(..) => gap,
        }
    }

    /// The range along `n` from `from`, whatever `n`'s length; `None` where
    /// a reading has no ends.
    fn range(&self, from: Point3<f64>, n: Vec3<f64>) -> Option<(f64, f64)> {
        let at = |x: f64| Interval::from_bounds(x, x);
        match self {
            Self::Part(part) => part.range(
                Point3::new(at(from.x), at(from.y), at(from.z)),
                Vec3::new(at(n.x), at(n.y), at(n.z)),
            ),
            Self::Cover(cover, _) => {
                // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
                //   place: a direction and a point chosen at f64 to read the cover along
                let at = T::from_f64;
                let (lo, hi) = cover.range_along(
                    Point3::new(at(from.x), at(from.y), at(from.z)),
                    Vec3::new(at(n.x), at(n.y), at(n.z)),
                );
                Some((lo.structure_ends()?.lo(), hi.structure_ends()?.hi()))
            }
        }
    }

    /// About the middle of it, which only aims a direction.
    fn centre(&self) -> Option<Point3<f64>> {
        let part = match self {
            Self::Part(part) => return Some(part.centre),
            Self::Cover(..) => self,
        };
        let along = |x, y, z| {
            let (lo, hi) = part.range(Point3::origin(), Vec3::new(x, y, z))?;
            Some(mid_param(lo, hi))
        };
        let centre = [
            along(1.0, 0.0, 0.0)?,
            along(0.0, 1.0, 0.0)?,
            along(0.0, 0.0, 1.0)?,
        ];
        (centre.iter().all(|x| x.is_finite())).then(|| Point3::new(centre[0], centre[1], centre[2]))
    }
}

/// **How far the sheet is from having no side that is a true edge**: the most
/// over its sides of the lesser of two lengths, past none where the side is no
/// point and the side across from it is another curve. A side is no point
/// where two of its control points differ, and two sides are not one curve run
/// alike where a corner of one is not the other's. A wall whose sides differ
/// elsewhere alone is answered as one with no edge. A side that is the one
/// across run the other way is a true edge: a sheet glued along the two holds
/// a Möbius strip, whose normal turns over, so no face of a solid runs across
/// them.
fn true_edge(net: &geom::NurbsSurface<Interval>) -> Interval {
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
    (across_v.min(row(0).max(row(nv - 1)))).max(across_u.min(column(0).max(column(nu - 1))))
}

/// The normals of `face`'s own plane and of the planes across its edges, the
/// first [`PLANES`] of them: a cut's own among them, which is what most often
/// parts two pieces of one wall, or one of them from a cap.
fn normals<T: geom_brep::ScalarLanes + Certifies>(
    body: &Body<T>,
    face: FaceKey,
) -> impl Iterator<Item = Vec3<f64>> {
    let across = (body.proven_face(face).boundary_by_loop())
        .flat_map(|(_, members, _)| members)
        .filter_map(|member| {
            // loop-discard: audited — a lone vertex has no face across it, and a direction less is
            // tried
            let BoundaryMember::Edge { he, .. } = member else {
                return None;
            };
            body.face_of_half_edge(body.mate(he)?)
        });
    core::iter::once(face)
        .chain(across)
        .filter_map(|on| {
            let geom::Surface::Plane { frame } = body.proven_face(on).surface().ok()? else {
                return None;
            };
            let mid = |x: T| middle(x.structure_brackets()?);
            let n = frame.axis();
            Some(Vec3::new(mid(n.x)?, mid(n.y)?, mid(n.z)?))
        })
        .take(PLANES)
}

/// **Whether two faces, one or both on a spline, are shown apart**: what
/// holds each ([`Hull`]) is parted along a direction, by a gap decided
/// positive once both allowances are taken off it, with each part's true edge
/// ([`Part::edge`]) in the one margin. That is past the band's
/// escalation width, as every gap that parts two faces is
/// ([`crate::separating`]). Two faces with no spline between them are other
/// readings', and are not shown so here.
///
/// A direction is a candidate alone, and which are tried decides only what
/// is shown: the normals of up to [`PLANES`] planes on and beside each face,
/// and the line between the two middles. They are one question, tried in turn.
pub(crate) fn spline_faces_apart<T: geom_brep::ScalarLanes + Certifies>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    band: Band,
) -> bool {
    if !on_spline(a, fa) && !on_spline(b, fb) {
        return false;
    }
    let (Some(p), Some(q)) = (Hull::of(a, fa, band), Hull::of(b, fb, band)) else {
        return false;
    };
    let (Some(from), Some(to)) = (p.centre(), q.centre()) else {
        return false;
    };
    let directions = normals(a, fa)
        .chain(normals(b, fb))
        .chain(core::iter::once(to - from));
    let gap = |direction: Vec3<f64>| {
        let at = |x: f64| Interval::from_bounds(x, x);
        let n = Vec3::new(at(direction.x), at(direction.y), at(direction.z));
        let ((p_lo, p_hi), (q_lo, q_hi)) = (p.range(from, direction)?, q.range(from, direction)?);
        let between = (at(q_lo) - at(p_hi)).max(at(p_lo) - at(q_hi));
        let gap = between / n.norm() - p.allowance() - q.allowance();
        let gap = q.with_edge(p.with_edge(gap));
        gap.ends().map(|_| gap)
    };
    let read = read_in_turn(OneCarrierRead::NetsApart, directions, |direction| {
        let ended = |ending| Ended { ending, report: () };
        let Some(gap) = gap(direction) else {
            return Ok(Err(ended(AttemptEnd::Unsettled)));
        };
        Ok::<_, core::convert::Infallible>(
            match decide(OneCarrierRead::NetGap, Margin::of(gap), band) {
                Ok(Sign::Positive) => Ok(Sign::Positive),
                Ok(Sign::Zero | Sign::Negative) => Err(ended(AttemptEnd::Unread)),
                Err(in_band) => Err(ended(in_band.into())),
            },
        )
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
