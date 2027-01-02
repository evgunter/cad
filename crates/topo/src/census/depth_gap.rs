//! **Two faces apart in depth about an axis, a centre or a circle, or off a
//! cone's line, and the directions those axes, centres and arcs aim across a
//! pair** —
//! the gap that parts a pair no direction separates (nested walls, a
//! cap inside a bore, a plug in a hole, a tube inside a tube), and the
//! directions arm 1's turned-direction test reads besides its own.
//!
//! **Two readers.** The census's arm 1 clears a cross-solid pair on a
//! gap ([`apart_in_depth`]). The clearance engine reads the same gaps
//! ([`gaps_in_depth`]) at a face pair's root, against the bound it was
//! asked, and discharges the root on one
//! (`crate::clearance`'s `parted_in_depth`): the embedding certificate
//! and every metric clearance bound rest on it. The census reads two
//! bodies in one frame; the engine reads each face from its side's seat
//! ([`Seat`]), a side read through a motion among them. What a face proposes
//! ([`face_read`]) and what is taken off a gap (the pads below) change
//! both readers' answers.
//!
//! A reach box reads a face's extent in linear coordinates; this reads
//! it in a radial one. A *depth* is the distance from an axis line, from
//! a centre, or from a circle (a torus's core), or the signed distance off
//! one of a cone's two lines in the half-plane of its axis, and each is
//! read for both faces of the pair. Where one face's greatest depth lies
//! below the other's least, no point of one is a point of the other, and the
//! two are at least that gap apart. A gap is all that is read: no depth
//! says two faces meet.
//!
//! **Each depth is read in its face's own coordinates**
//! (`[placement.frame]`): where the two faces' bodies stand in two
//! frames, a site one face proposes is carried into the other's
//! coordinates through the two seats' relative motion
//! ([`Around::moved`]), which keeps every distance.
//!
//! **Which depths.** Each face of the pair proposes every site its cover
//! is measured about ([`Cover::about`]: a cylinder wall's or a cone's
//! axis, a cone's two lines, a sphere's centre, a torus's core circle),
//! whether or not the face lies at a level about it, and the axis of
//! every circle or ellipse on its boundary ([`face_read`]).
//!
//! **The bounds.** A face's depths are read off its cover
//! ([`face_cover`]): its distance range from an axis line, from a
//! centre, from a core circle, or off a cone's line
//! ([`Cover::range_about`]), which on a level the face lies at is that
//! level wherever the trim leaves it.
//!
//! A least axis or centre depth is topo's reading of the face's nearest
//! distance from that line or point ([`face_nearest`]), which on a
//! plane face reads its boundary where the least point lies `Out`.
//!
//! The margin is the gap less what its reader allows the two faces. The
//! clearance engine, the Boolean's pair doors and the drafts take off both
//! faces' [`sweep_pad_width`] ([`swept`]), the pad the reach boxes' gap takes, a tolerance that holds the
//! boundary's vertices certified within ε of the face. The census's pair
//! readings and the separation doors take off the faces' own error ([`super::face_pair::face_own_error`]). Where a
//! plane's least point is placed ([`face_nearest`]) adds no error to either: it
//! is read as out of the face only where that is decided past the band.
//! Only a definite Positive clears; a Zero, a Negative, a bound that is
//! not a number, an escalation or a face with no cover says nothing of
//! the pair, which goes on to its reader's other arms (arm 1's refusal;
//! the engine's cells). A pair that touches has no gap and is never
//! cleared here.
//!
//! The same depths also aim directions ([`toward`]): the offset from an
//! axis or centre to the other face's nearest segment point, which arm
//! 1's turned-direction test reads; the faces' arcs and the sites their
//! covers are measured about ([`Cover::about`]) aim more ([`across`]). That proposes; it decides nothing.

use geom::cover::{Around, Cover, Site};
use geom_core::k_stats::{AttemptEnd, Ended, Pick, decide, read_in_turn, steer_at};
use geom_core::{
    Band, BandWidth, Decide, Margin, Point3, RigidMotion, Sign, Vec3, is_finite_length,
};

use crate::body::Body;
use crate::boxes::sweep_pad_width;
use crate::cover::{
    RowAllowance, boundary_nearest, edge_end_point, face_cover, face_cover_within, face_nearest,
};
use crate::entity::FaceKey;
use crate::live::BoundaryMember;
use crate::seat::Seat;

geom_core::decisions! {
    /// Whether two faces' depths along one direction stand apart.
    pub enum DepthGapRead {
        /// The two depths stand apart.
        Gap,
        /// A depth's centre stands off the other face.
        Toward,
        /// A direction across an arc has a length.
        Across,
        /// Which of two boundary segments is nearer a depth's centre: a pick
        /// off the record ([`toward`]).
        Nearer,
    }
}

/// A depth, and where it came from.
#[derive(Clone, Copy, Debug)]
pub(super) struct Proposed<T: geom_core::Real> {
    pub(super) depth: Around<T>,
    pub(super) source: Source<T>,
}

/// What proposed a depth.
#[derive(Clone, Copy, Debug)]
pub(super) enum Source<T: geom_core::Real> {
    /// The face's cover: a site it is measured about ([`Cover::about`]).
    Cover,
    /// A circle or ellipse arc on the boundary, with its two ends.
    Arc(Point3<T>, Point3<T>),
}

/// A face as the depth gap reads it ([`face_read`]).
pub(crate) struct Read<T: geom_core::Real> {
    /// The face's cover.
    pub(super) cover: Cover<T>,
    /// The boundary's straight edges by their ends, and its isolated
    /// vertices as points.
    pub(super) segments: Vec<(Point3<T>, Point3<T>)>,
    pub(super) depths: Vec<Proposed<T>>,
}

/// **`f` read for the depth gap** (module docs): its cover, its
/// straight edges, and the depths it proposes — every site its cover is
/// measured about and the axis of every conic on its boundary. `None`
/// for a face with no cover.
///
/// # Panics
///
/// Where `f` or a record on the walk from it does not resolve, as
/// [`face_cover`]: a torn boundary is not one with no claim.
pub(crate) fn face_read<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    f: FaceKey,
    band: Band,
) -> Option<Read<T>> {
    // cover-reader: refuses — each face's cover's distance range from an axis or a centre clears on a depth gap: a looser cover raises the greatest depth and lowers the least, refusing a pair that is apart
    Some(read_under(body, f, face_cover(body, f, band).ok()?))
}

/// [`face_read`] under the cover a reader that holds its own bound on
/// the face's rows reads ([`face_cover_within`]).
///
/// # Panics
///
/// As [`face_read`].
pub(crate) fn face_read_within<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    f: FaceKey,
    band: Band,
    allowance: RowAllowance<T>,
) -> Option<Read<T>> {
    // cover-reader: refuses — the clearance engine's face cover at the allowance its window holds, read as face_read's: a looser cover raises the greatest depth and lowers the least, refusing a pair that is apart
    Some(read_under(
        body,
        f,
        face_cover_within(body, f, band, allowance).ok()?,
    ))
}

impl<T: geom_core::Real> Read<T> {
    /// The face's cover, for a row that reads the box the depths are
    /// measured off.
    #[cfg(test)]
    pub(crate) fn cover(&self) -> &Cover<T> {
        &self.cover
    }

    /// The axis of the first circle or ellipse on the boundary: the normal of
    /// the plane that a rim of the face lies in.
    pub(super) fn rim(&self) -> Option<geom::Line<T>> {
        self.depths.iter().find_map(|p| match (p.depth, p.source) {
            (Around::Line(line), Source::Arc(..)) => Some(line),
            _ => None,
        })
    }

    /// The two ends of that circle's or ellipse's arc.
    pub(super) fn rim_ends(&self) -> Option<(Point3<T>, Point3<T>)> {
        self.depths.iter().find_map(|p| match p.source {
            Source::Arc(p, q) => Some((p, q)),
            Source::Cover => None,
        })
    }

    /// The depths the face's cover proposes ([`Source::Cover`]).
    fn cover_sites(&self) -> Vec<Around<T>> {
        self.depths
            .iter()
            .filter(|p| matches!(p.source, Source::Cover))
            .map(|p| p.depth)
            .collect()
    }
}

/// The depth gap's reading of `f` under `cover`, the face's
/// ([`face_read`]).
#[expect(
    clippy::disallowed_methods,
    reason = "a boundary conic's axis line proposed as a depth site: Centre::axis_line's (work/curve/topos-reporters-and-turning-axes-of-a-conic-read-its-centre-and-wait-on-the-centre-datum.md)"
)]
fn read_under<T: geom_brep::ScalarLanes>(body: &Body<T>, f: FaceKey, cover: Cover<T>) -> Read<T> {
    let face = body.proven_face(f);
    let mut depths: Vec<Proposed<T>> = cover
        .about()
        .into_iter()
        .map(|depth| Proposed {
            depth,
            source: Source::Cover,
        })
        .collect();
    let mut segments = Vec::new();
    for member in face.boundary() {
        let (ek, edge) = match member {
            BoundaryMember::Isolated { point, .. } => {
                segments.push((point, point));
                continue;
            }
            BoundaryMember::Edge { edge, .. } => (edge.key(), edge),
        };
        let Some(carrier) = edge.certified().map(geom_brep::EdgeCurve::carrier) else {
            continue;
        };
        let ends = (
            edge_end_point(body, ek, edge.record().he_plus, "he_plus"),
            edge_end_point(body, ek, edge.record().he_minus, "he_minus"),
        );
        if super::edge_line(body, ek).is_some() {
            segments.push(ends);
        } else if let Some(conic) = carrier.conic() {
            depths.push(Proposed {
                depth: Around::Line(conic.frame().axis_line()),
                source: Source::Arc(ends.0, ends.1),
            });
        }
    }
    Read {
        cover,
        segments,
        depths,
    }
}

/// `v` less its component along `n`'s direction, and that component.
pub(super) fn split<T: Decide>(v: Vec3<T>, n: Vec3<T>) -> (Vec3<T>, T) {
    let n = n.normalize();
    let along = v.dot(n);
    (v - n * along, along)
}

/// The offset from `depth`'s axis or centre to the nearest point of the
/// segment `p q`, in the projection that depth reads: off the axis, or
/// from the centre. Its norm is the segment's least depth. `None` for a
/// core's or a meridian line's depth.
///
/// The nearest point is `p + s·w`, `w` the segment's projection, `s` the
/// quotient `−(u·w)/(w·w)` clamped to `[0, 1]`. Where the quotient is
/// not a bounded number (the projection's length is not decided
/// positive: a point, or a segment along the axis), `s` is the whole
/// range `[0, 1]`, at every scalar. Over a box whose `w` only contains
/// zero, a member with `w > 0` has its nearest point anywhere along the
/// segment, so only the whole range holds every member's offset; at a
/// point scalar, where `w` is exactly zero, the range is the end `p`.
fn nearest_offset<T: Decide>(depth: Around<T>, p: Point3<T>, q: Point3<T>) -> Option<Vec3<T>> {
    let (u, w) = match depth {
        Around::Line(geom::Line { origin, dir: axis }) => {
            let a = axis.get().normalize();
            (split(p - origin, a).0, split(q - p, a).0)
        }
        Around::Point(center) => (p - center, q - p),
        Around::Circle(_) | Around::Meridian(_) => return None,
    };
    let length = w.dot(w);
    let s = -(u.dot(w)) / length;
    let s = if s.is_bounded() {
        s.max(T::zero()).min(T::one())
    } else {
        T::zero()
    };
    // Not decided positive: `[0, 1]` (the end `p` where it is exactly zero).
    let range = length.select_le_zero(T::zero(), T::one());
    Some(u + w * length.select_le_zero(range, s))
}

/// The greatest of `bounds`, or `None` where there is none or one is
/// not a number (`max` would drop it).
pub(super) fn greatest<T: Decide>(bounds: impl Iterator<Item = Option<T>>) -> Option<T> {
    let mut acc: Option<T> = None;
    for b in bounds {
        let b = b.filter(|b| is_finite_length(*b))?;
        acc = Some(acc.map_or(b, |m| m.max(b)));
    }
    acc
}

/// `lo − hi`, less what the two faces are allowed: a lower bound on how far
/// they stand apart ([`clears`]).
fn gap<T: Decide>(hi: T, lo: T, allowed: BandWidth) -> T {
    lo - hi - allowed.at::<T>()
}

/// **Both faces' [`sweep_pad_width`]**, what a reader whose own error is not
/// derived allows a pair.
pub(crate) fn swept(band: Band) -> BandWidth {
    sweep_pad_width(band).times(geom_core::lit!(2.0))
}

/// Whether a gap shows the two faces apart. One that does not says nothing:
/// the next is read, and then the faces are.
fn clears<T: Decide>(gap: T, band: Band) -> bool {
    crate::validate::shown_apart(DepthGapRead::Gap, geom_core::DistanceFloor::of(gap), band)
}

/// An upper bound on the depth about `around` over the face read as
/// `read`, `around` in the face's coordinates.
pub(super) fn greatest_on<T: Decide>(read: &Read<T>, around: &Around<T>) -> Option<T> {
    greatest([Some(read.cover.farthest_about(around))].into_iter())
}

/// A lower bound on the depth about `around` over the face `f`, read as
/// `read`, `around` in the face's coordinates; `None` for a face with
/// no claim.
pub(super) fn least_on<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    f: FaceKey,
    read: &Read<T>,
    around: &Around<T>,
    band: Band,
) -> Option<T> {
    let near = match *around {
        // cover-reader: refuses — a face's nearest distance where its least lies on the boundary: a looser reading lowers the least depth, refusing a pair that is apart
        Around::Line(line) => face_nearest(body, f, &read.cover, &Site::Line(line), band),
        // cover-reader: refuses — a face's nearest distance where its least lies on the boundary: a looser reading lowers the least depth, refusing a pair that is apart
        Around::Point(center) => face_nearest(body, f, &read.cover, &Site::Point(center), band),
        Around::Circle(_) => read.cover.nearest_about(around),
        Around::Meridian(line) => {
            let own = read.cover.nearest_about(around);
            let axis = line.axis();
            // A plane's boundary may stand farther off the axis than its
            // cover does.
            // cover-reader: refuses — a face's nearest distance where its least lies on the boundary: a looser reading lowers the least depth, refusing a pair that is apart
            boundary_nearest(body, f, &Site::Line(axis), band).map_or(own, |near| {
                let heights = (read.cover).range_along(axis.origin, axis.dir.get().normalize());
                own.max(line.least_over(near, heights))
            })
        }
    };
    greatest([Some(near)].into_iter())
}

/// **A site either face proposes, in both faces' coordinates**
/// ([`gaps_in_depth`]).
#[derive(Clone, Copy)]
struct Carried<T: geom_core::Real> {
    in_a: Around<T>,
    in_b: Around<T>,
}

/// A face of a body, as the depth gap reads it.
type Seated<'r, T> = (Seat<'r, T>, FaceKey, &'r Read<T>);

/// **One depth to read two faces in**: a site either proposes, in the
/// coordinates of each, and which of the two is the farther out.
struct Order<'r, T: geom_core::Real> {
    outer: (&'r Body<T>, FaceKey, &'r Read<T>, Around<T>),
    inner: (&'r Read<T>, Around<T>),
}

impl<T: geom_brep::ScalarLanes> Order<'_, T> {
    /// The outer face's least depth less the inner's greatest, less
    /// `allowed`, where both are read. A least bound costs a point
    /// placement, so it is read only against a greatest that there is.
    fn gap(&self, allowed: BandWidth, band: Band) -> Option<T> {
        let (body, f, read, at) = &self.outer;
        let hi = greatest_on(self.inner.0, &self.inner.1)?;
        let lo = least_on(body, *f, read, at, band)?;
        Some(gap(hi, lo, allowed))
    }
}

/// **Every depth to read two faces in** ([`gaps_in_depth`]): each site
/// either proposes, in both orders of the two.
fn orders<'r, T: geom_brep::ScalarLanes>(
    (seat_a, a, ra): Seated<'r, T>,
    (seat_b, b, rb): Seated<'r, T>,
) -> impl Iterator<Item = Order<'r, T>> {
    let (body_a, body_b) = (seat_a.body(), seat_b.body());
    let carry =
        |into: Option<RigidMotion<T>>, site: Around<T>| into.map_or(site, |m| site.moved(&m));
    // One reading of the relative motion, and its inverse: two readings
    // would be two motions at `f64`, ulps apart.
    let frames = seat_a
        .relative(&seat_b)
        .and_then(|into_a| Ok((into_a, into_a.map(RigidMotion::inverse).transpose()?)));
    let sites = frames.ok().into_iter().flat_map(move |(into_a, into_b)| {
        let of_a = ra.depths.iter().map(move |p| Carried {
            in_a: p.depth,
            in_b: carry(into_b, p.depth),
        });
        let of_b = rb.depths.iter().map(move |p| Carried {
            in_a: carry(into_a, p.depth),
            in_b: p.depth,
        });
        of_a.chain(of_b)
    });
    sites.flat_map(move |Carried { in_a, in_b }| {
        [
            Order {
                outer: (body_b, b, rb, in_b),
                inner: (ra, in_a),
            },
            Order {
                outer: (body_a, a, ra, in_a),
                inner: (rb, in_b),
            },
        ]
    })
}

/// **Each gap in depth between two faces**, read as `ra`, `rb`
/// ([`face_read`]) off the bodies of their seats, each in its body's
/// coordinates.
///
/// For each depth either proposes and each order of the two, one face's
/// least depth less the other's greatest, less `allowed`, where both are
/// read; each face's depth about the site is read in its own
/// coordinates, a site of `b`'s carried into `a`'s through the seats'
/// relative motion ([`Seat::relative`]) and one of `a`'s into `b`'s
/// through its inverse. A gap that is positive bounds
/// the faces' separation from below; any other says nothing of the
/// pair, and a relative motion that does not hold finite numbers
/// yields no gap.
///
/// # Panics
///
/// As [`face_read`].
pub(crate) fn gaps_in_depth<'r, T: geom_brep::ScalarLanes>(
    a: Seated<'r, T>,
    b: Seated<'r, T>,
    allowed: BandWidth,
    band: Band,
) -> impl Iterator<Item = T> + 'r {
    orders(a, b).filter_map(move |order| order.gap(allowed, band))
}

/// **Whether the faces `a` of `x` and `b` of `y`, read as `ra`, `rb`
/// ([`face_read`]) in one frame, are apart in some depth** either
/// proposes (module docs): whether a gap of [`gaps_in_depth`], less
/// `allowed`, shows it. Each gap is a proof by itself, so each is an attempt
/// at one question: one that clears leaves nothing of the others open,
/// whichever of the two faces is handed in first.
///
/// # Panics
///
/// As [`face_read`].
pub(super) fn apart_in_depth<T: geom_brep::ScalarLanes>(
    (x, a, ra): (&Body<T>, FaceKey, &Read<T>),
    (y, b, rb): (&Body<T>, FaceKey, &Read<T>),
    allowed: BandWidth,
    band: Band,
) -> bool {
    let orders = orders((Seat::own(x), a, ra), (Seat::own(y), b, rb));
    crate::separating::any_parts(orders, |order| {
        let gap = order.gap(allowed, band);
        Some(gap.is_some_and(|gap| clears(gap, band)))
    }) == Some(true)
}

/// [`toward`], then [`across`].
pub(super) fn proposed<T: Decide>(
    ra: &Read<T>,
    rb: &Read<T>,
    band: Band,
) -> Vec<geom_core::UnitVec3<T>> {
    let mut dirs = toward(ra, rb, band);
    dirs.extend(across(ra, rb, band));
    dirs
}

/// **The directions the depths of two faces, read as `ra` and `rb`
/// ([`face_read`]), aim across the pair**: for each axis or centre one
/// face proposes, the offset from it to the other face's nearest
/// boundary segment point, off the axis or from the centre. This only
/// proposes. Arm 1 reads both faces' reaches along each direction
/// ([`crate::separating::parted_by`]), and the gap there is
/// the certificate, whatever aimed it. A core depth or a boundary with
/// no segment proposes nothing, and neither does an offset the band cannot
/// read as a unit direction.
///
/// **One segment is aimed at, and its offset taken whole.** Over a box
/// that does not say which of two is nearer, the hull of their offsets
/// aims at neither, and can hold zero and aim nowhere. So the pick is off
/// the record and on the run's band, and segments as near as each other
/// keep the first at every scalar (ledger row F91). A member may take
/// another segment than its box did, and two things are true of it all the
/// same: the gap along the box's aim is decided for every member, and what
/// it leaves undecided ([`DepthGapRead::Toward`]) is of the distance of the
/// nearest segment, whichever that is, and not of the one kept
/// ([`off_all`]).
///
/// The same axis proposed twice (a cover's and each coaxial rim's)
/// proposes two directions that agree only to rounding. Both are kept:
/// a second reading of a span that no verdict depends on.
pub(super) fn toward<T: Decide>(
    ra: &Read<T>,
    rb: &Read<T>,
    band: Band,
) -> Vec<geom_core::UnitVec3<T>> {
    [(ra, rb), (rb, ra)]
        .into_iter()
        .flat_map(|(own, other)| {
            own.depths.iter().filter_map(|proposed| {
                let offsets: Vec<_> = other
                    .segments
                    .iter()
                    .filter_map(|&(p, q)| nearest_offset(proposed.depth, p, q))
                    .map(|o| (o.norm(), o))
                    .filter(|&(far, _)| is_finite_length(far))
                    .collect();
                let (_, kept) = offsets.iter().copied().reduce(|kept, o| {
                    let nearer = Margin::of(kept.0 - o.0);
                    match steer_at(DepthGapRead::Nearer, nearer, "F91", band) {
                        Pick::Positive => o,
                        Pick::Negative | Pick::Tie => kept,
                    }
                })?;
                let off = off_all(offsets.iter().map(|&(far, _)| far), band);
                off.then(|| geom_core::UnitVec3::along(kept))
            })
        })
        .collect()
}

/// **Whether every one of `distances` is off zero**, one question: the sign
/// of the least of them, and where a box leaves that undecided, `Zero` where
/// one of them is. A segment on an axis at every member is at a distance
/// that the algebra proves zero, and its least with one undecided beside it
/// is a number of the box's width.
fn off_all<T: Decide>(distances: impl Iterator<Item = T> + Clone, band: Band) -> bool {
    let unread = || Ended {
        ending: AttemptEnd::Unread,
        report: (),
    };
    // The least first, then each on its own.
    let attempts = core::iter::once(None).chain(distances.clone().map(Some));
    let answer = read_in_turn(DepthGapRead::Toward, attempts, |one| {
        let asked = one.map_or_else(|| distances.clone().reduce(T::min), Some);
        Ok::<_, core::convert::Infallible>(asked.ok_or_else(unread).and_then(|x| {
            let sign = decide(DepthGapRead::Toward, Margin::of(x), band).map_err(|e| Ended {
                ending: AttemptEnd::Undecided(e.erased()),
                report: (),
            })?;
            // One that is off zero says nothing of the rest.
            if one.is_some() && sign != Sign::Zero {
                return Err(unread());
            }
            Ok(sign)
        }))
    });
    matches!(answer, Ok(Ok(Sign::Positive)))
}

/// **The directions two faces, read as `ra` and `rb` ([`face_read`]),
/// aim across the pair from their own arcs and cover sites**, which
/// [`toward`] does not read:
///
/// - each circle or ellipse arc on either boundary proposes its chord's
///   normal in the conic's plane, `n̂ × (q − p)` for the arc's ends `p`,
///   `q` and the conic's normal `n`. An arc of a conic lies on one side
///   of its chord, and a flat cut along the chord (a D's flat, a
///   half-disc's diameter, the line through a lens's tips) faces that
///   way. A closed rim (`p = q`) has no chord and proposes nothing: the
///   wall it bounds proposes through its cover's sites, below;
/// - every pair of sites the two covers are measured about
///   ([`Cover::about`]), one from each face, proposes the line between
///   them: the offset of each axis's origin off the other's (for
///   parallel axes, the line of centres), the two axes' common normal, and
///   each axis itself, along which two walls about one axis stand apart;
///   the offset of a centre off an axis; the offset between two centres. A
///   torus's core proposes nothing. A face with no site and no straight edge, which
///   nothing else aims at (the flat end of a thread, a flat with a spline
///   outline), is aimed at by the centre of its cover's ball.
///
/// Two skew axes propose their common normal as well. A cylinder wall's
/// seam rulings run along its axis, so [`toward`]'s offset from the other axis
/// to the wall's nearest ruling point is that normal wherever the nearest point
/// lies inside the ruling; a screw's wall has an axis and no ruling.
///
/// That is at most one direction per arc of the two boundaries, and
/// five per pair of cover sites. As [`toward`]'s, they only propose, and
/// an offset the band cannot read as a unit proposes nothing.
pub(super) fn across<T: Decide>(
    ra: &Read<T>,
    rb: &Read<T>,
    band: Band,
) -> Vec<geom_core::UnitVec3<T>> {
    let unit = |v: Vec3<T>| geom_core::UnitVec3::new(v, DepthGapRead::Across, band).ok();
    let chords = [ra, rb].into_iter().flat_map(|read| {
        read.depths
            .iter()
            .filter_map(|proposed| match (proposed.depth, proposed.source) {
                (Around::Line(geom::Line { dir: axis, .. }), Source::Arc(p, q)) => {
                    unit(axis.get().normalize().cross(q - p))
                }
                _ => None,
            })
    });
    let off = |x: Point3<T>, origin: Point3<T>, axis: Vec3<T>| unit(split(x - origin, axis).0);
    let line_of = |x: Around<T>, y: Around<T>| match (x, y) {
        (
            Around::Line(geom::Line { origin: o, dir: a }),
            Around::Line(geom::Line { origin: p, dir: b }),
        ) => {
            // The sine between the two, as a length over the distance of
            // their origins.
            let square = a.get().cross(b.get()) * (p - o).norm();
            let lines = [off(p, o, a.get()), off(o, p, b.get()), unit(square)];
            lines.into_iter().chain([Some(a), Some(b)]).collect()
        }
        (Around::Line(geom::Line { origin, dir: axis }), Around::Point(center))
        | (Around::Point(center), Around::Line(geom::Line { origin, dir: axis })) => {
            vec![off(center, origin, axis.get())]
        }
        (Around::Point(c), Around::Point(d)) => vec![unit(d - c)],
        _ => Vec::new(),
    };
    let sites = |read: &Read<T>| {
        let own = read.cover_sites();
        if own.is_empty() && read.segments.is_empty() {
            return vec![Around::Point(read.cover.ball().0)];
        }
        own
    };
    let theirs = sites(rb);
    let pairs = sites(ra)
        .into_iter()
        .flat_map(|x| theirs.iter().flat_map(move |&y| line_of(x, y)));
    chords.chain(pairs.flatten()).collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use geom::Surface;
    use geom::cover::{CoverSpan, ParamWindow};
    use geom_core::Tol;

    use super::*;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
        Point3::new(x, y, z)
    }

    fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
        Vec3::new(x, y, z)
    }

    /// The circle of radius `r` about `c` in the plane normal to `z`.
    fn rim_about(c: Point3<f64>, r: f64) -> Cover<f64> {
        Cover::arc(
            &geom::Frame::new(c, v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            (r, r),
            CoverSpan::Whole,
        )
        .unwrap()
    }

    /// **No proof is asked of a gap that reads zero**, at a symbolic scalar.
    /// Red where [`crate::validate::shown_apart`] decides it as a
    /// value.
    #[test]
    fn a_gap_that_reads_zero_asks_for_no_normal_form() {
        use geom_core::sym::{ParamSymbol, SymBudget, profile, with_session};
        use geom_core::{Interval, Real as _, Sym};
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 16,
        };
        let ((cleared, walks), _) = with_session(budget, || {
            let x = |id, at| Sym::param_over(ParamSymbol::new(id), Interval::from_f64(at), at, at);
            let (x, y) = (x(1, 1.0), x(2, 2.0));
            let (lo, hi) = (
                (x + y).powi(2),
                x.powi(2) + x * y * Sym::from_f64(2.0) + y.powi(2),
            );
            profile::start_profile();
            let cleared = clears(lo - hi, band());
            (cleared, profile::take_profile().walk_ledger())
        });
        assert!(!cleared);
        assert_eq!(walks, "", "a gap asked for a normal form");
    }

    fn z_axis() -> Around<f64> {
        Around::Line(geom::Line {
            origin: p(0.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::along(v(0.0, 0.0, 2.0)),
        })
    }

    fn core(radius: f64) -> Around<f64> {
        Around::Circle(geom::cover::Core {
            axis: geom::Line {
                origin: p(0.0, 0.0, 0.0),
                dir: geom_core::UnitVec3::along(v(0.0, 0.0, 1.0)),
            },
            radius,
        })
    }

    /// **The clear is a strict gap past the pad, and nothing less.** A
    /// gap of 0.1 clears; a band's width, none, or half the pads do not:
    /// those touch, and arm 1 keeps refusing them. Red where the pads
    /// are dropped or a Zero is read as apart.
    #[test]
    fn a_gap_clears_only_past_the_pad() {
        let band = band();
        let pad = 2.0 * sweep_pad_width(band).get();
        assert!(clears(gap(0.85, 0.95, swept(band)), band), "0.1 clears");
        assert!(
            !clears(gap(0.95 - band.zero(), 0.95, swept(band)), band),
            "a band's width is a touch"
        );
        assert!(
            !clears(gap(0.95, 0.95, swept(band)), band),
            "no gap is a touch"
        );
        assert!(
            !clears(gap(0.95 - 0.5 * pad, 0.95, swept(band)), band),
            "inside the pads"
        );
        assert!(
            !clears(gap(0.95 - pad, 0.95, swept(band)), band),
            "exactly the pads, a Zero"
        );
        assert!(!clears(gap(1.05, 0.95, swept(band)), band), "an overlap");
        assert!(
            !clears(gap(f64::NAN, 0.95, swept(band)), band),
            "not a number"
        );
    }

    /// **A coaxial circle reads at its radius from both sides**, and one
    /// moved 0.05 off the axis reads `0.85 ± 0.05`. Red where the
    /// circle's offset is dropped or added the wrong way.
    #[test]
    fn a_rim_reads_at_its_radius_and_its_offset() {
        let depth = z_axis();
        assert_eq!(
            rim_about(p(0.0, 0.0, 3.0), 0.85).range_about(&depth),
            (0.85, 0.85),
            "coaxial"
        );
        let (lo, hi) = rim_about(p(0.05, 0.0, 0.0), 0.85).range_about(&depth);
        assert!((hi - 0.9).abs() < 1e-15, "off the axis, above: {hi}");
        assert!((lo - 0.8).abs() < 1e-15, "off the axis, below: {lo}");
    }

    /// **The offset to a segment runs off the axis to its nearest
    /// point**, or from the centre to it, and a core depth proposes none.
    /// Red where the offset keeps its part along the axis, or is read at
    /// an end the segment is not nearest at.
    #[test]
    fn a_segments_offset_runs_to_its_nearest_point() {
        let at = |depth, a, b| nearest_offset(depth, a, b).map(|o: Vec3<f64>| (o.x, o.y, o.z));
        assert_eq!(
            at(z_axis(), p(1.0, 1.0, 5.0), p(3.0, 1.0, 5.0)),
            Some((1.0, 1.0, 0.0)),
            "beside the axis, nearest at an end"
        );
        assert_eq!(
            at(z_axis(), p(-2.0, 1.0, 5.0), p(2.0, 1.0, 7.0)),
            Some((0.0, 1.0, 0.0)),
            "across the axis, nearest inside"
        );
        let centre = Around::Point(p(0.0, 0.0, 0.0));
        assert_eq!(
            at(centre, p(-2.0, 1.0, 5.0), p(2.0, 1.0, 5.0)),
            Some((0.0, 1.0, 5.0)),
            "from a centre"
        );
        assert_eq!(
            at(core(2.0), p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)),
            None,
            "a core"
        );
    }

    /// What `toward` aims at from the `z` axis to the segments that run
    /// along it over `feet`, and what it leaves on the record.
    fn aims<T: Decide>(
        feet: &[(T, T)],
    ) -> (Vec<Vec3<T>>, Vec<(geom_core::Predicate, geom_core::Sign)>) {
        let c = T::from_f64;
        let at = |x: f64, y: f64, z: f64| Point3::new(c(x), c(y), c(z));
        let frame = geom::Frame::new(
            at(0.0, 0.0, 0.0),
            Vec3::new(c(0.0), c(0.0), c(1.0)),
            Vec3::new(c(1.0), c(0.0), c(0.0)),
        );
        let read = |segments, depths| Read {
            cover: Cover::arc(&frame, (c(1.0), c(1.0)), CoverSpan::Whole).unwrap(),
            segments,
            depths,
        };
        let axis = Proposed {
            depth: Around::Line(geom::Line {
                origin: at(0.0, 0.0, 0.0),
                dir: geom_core::UnitVec3::exact_z(),
            }),
            source: Source::Cover,
        };
        let along = |&(x, y): &(T, T)| (Point3::new(x, y, c(5.0)), Point3::new(x, y, c(7.0)));
        let own = read(Vec::new(), vec![axis]);
        let other = read(feet.iter().map(along).collect(), Vec::new());
        let (aims, record) = geom_core::k_stats::detached(|| toward(&own, &other, band()));
        let log = record.recorded().verdicts.iter();
        (
            aims.into_iter().map(|u| u.get()).collect(),
            log.map(|v| (v.predicate, v.sign)).collect(),
        )
    }

    /// **Segments as near as each other are aimed at alike at every
    /// scalar**: the first of them, and with the first as near only within
    /// the band; a segment nearer by more is aimed at wherever it stands.
    /// The box's aim holds the nominal's and is as narrow as rounding, and
    /// both leave one record. Red where the box hulls the offsets: opposite
    /// ones then aim nowhere and leave nothing, and two a quarter turn apart
    /// aim between the two.
    #[test]
    fn a_tie_between_segments_aims_at_the_first_at_every_scalar() {
        use geom_core::Real as _;
        use geom_core::interval::Interval;
        use geom_core::test_support::RawEnds as _;
        let r: f64 = 8e-4;
        let hair = 0.5 * band().zero();
        for (what, feet, first) in [
            ("opposite", [(-r, 0.0), (r, 0.0)], (-r, 0.0)),
            ("a quarter turn apart", [(r, 0.0), (0.0, r)], (r, 0.0)),
            (
                "the second a hair nearer",
                [(r, 0.0), (0.0, r - hair)],
                (r, 0.0),
            ),
            (
                "the second nearer",
                [(r, 0.0), (0.0, 0.5 * r)],
                (0.0, 0.5 * r),
            ),
        ] {
            let (point, logged) = aims::<f64>(&feet);
            let lift = |(x, y)| (Interval::from_f64(x), Interval::from_f64(y));
            let (boxed, boxed_logged) = aims::<Interval>(&feet.map(lift));
            assert_eq!(logged, boxed_logged, "{what}: the two records");
            assert_eq!(logged.len(), 1, "{what}: one aim, on the record");
            assert_eq!((point.len(), boxed.len()), (1, 1), "{what}: one aim each");
            let (point, boxed) = (point[0], boxed[0]);
            let unit = first.0.hypot(first.1);
            assert!(
                (point.x - first.0 / unit).abs() < 1e-12
                    && (point.y - first.1 / unit).abs() < 1e-12,
                "{what}: {point:?}"
            );
            for (b, p) in [(boxed.x, point.x), (boxed.y, point.y), (boxed.z, point.z)] {
                assert!(
                    b.lo() <= p + 1e-12 && p - 1e-12 <= b.hi() && b.hi() - b.lo() < 1e-9,
                    "{what}: {b:?} about {p}"
                );
            }
        }
    }

    /// **What the record says of an aim is true of every member**: over a
    /// box whose second segment reaches the axis, a member aims nowhere,
    /// and the box, which keeps the first segment, logs no aim either. Where
    /// the second stops short of the axis, but not of the first, the box
    /// aims and logs what each member logs. Red where the length asked is
    /// the kept offset's.
    #[test]
    fn a_box_logs_an_aim_only_where_every_member_has_one() {
        use geom_core::Real as _;
        use geom_core::interval::Interval;
        let r: f64 = 8e-4;
        let zero = Interval::from_f64(0.0);
        let first = (Interval::from_f64(r), zero);
        for (least, most, aim) in [(0.0, 2.0 * r, false), (0.9 * r, 1.2 * r, true)] {
            let second = (zero, Interval::from_bounds(least, most));
            let (boxed, logged) = aims::<Interval>(&[first, second]);
            assert_eq!(boxed.len(), usize::from(aim), "from {least:e}: {boxed:?}");
            let mut member_logs = Vec::new();
            for y in [least, r, most] {
                let (point, logged) = aims::<f64>(&[(r, 0.0), (0.0, y)]);
                assert_eq!(point.len(), usize::from(y > 0.0), "at {y:e}");
                member_logs.push(logged);
            }
            let alike = member_logs.iter().all(|m| *m == logged);
            assert_eq!(alike, aim, "from {least:e}: {logged:?} {member_logs:?}");
        }
    }

    /// **A segment on the axis at every member leaves `Zero` over a box
    /// too**, though its enclosure is wide and the segment beside it is
    /// undecided: the axis and the segment on it are turned by one boxed
    /// angle, and the other segment crosses the axis inside the box. In
    /// either order, and as `f64` does at the nominal. Red where only the
    /// least of the two distances is asked: it is undecided where the
    /// segment on the axis comes second.
    #[test]
    fn a_segment_on_the_axis_by_identity_leaves_its_zero_beside_an_undecided_one() {
        use geom_core::{Interval, ParamSymbol, Sym};
        /// The two distances from the axis that `turn` tilts: of a segment
        /// on it, and of one that `slide` moves across it.
        fn distances<T: Decide>(turn: T, slide: T) -> [T; 2] {
            let c = T::from_f64;
            let axis = Vec3::new(T::zero(), T::zero() - turn.sin(), turn.cos());
            let origin = Point3::new(c(0.1), c(0.2), c(0.3));
            let dir = geom_core::UnitVec3::along(axis);
            let site = Around::Line(geom::Line { origin, dir });
            [T::zero(), slide].map(|by| {
                let at = |h: f64| origin + axis * c(h) + Vec3::new(by, T::zero(), T::zero());
                nearest_offset(site, at(5.0), at(7.0)).unwrap().norm()
            })
        }
        let logged = |work: &dyn Fn() -> bool| {
            let (off, record) = geom_core::k_stats::detached(work);
            let recorded = record.recorded();
            let signs: Vec<_> = recorded.verdicts.iter().map(|v| v.sign).collect();
            (off, signs, recorded.escalations.len())
        };
        let zero = (false, vec![Sign::Zero], 0);
        let [on, by] = distances(0.0, 1e-4);
        for pair in [[on, by], [by, on]] {
            assert_eq!(logged(&|| off_all(pair.into_iter(), band())), zero, "f64");
        }
        let budget = geom_core::SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        geom_core::sym::with_session_rules(budget, geom_core::SymRules::shipped(), || {
            let boxed = |id, half: f64| -> Sym<Interval> {
                let over = Interval::from_bounds(-half, half);
                Sym::param_over(ParamSymbol::new(id), over, -half, half)
            };
            let [on, by] = distances(boxed(1, 1e-2), boxed(2, 1e-3));
            let alone = |x| logged(&|| off_all([x].into_iter(), band()));
            assert_eq!(alone(on), zero, "the segment on the axis, alone");
            assert_eq!(alone(by), (false, vec![], 1), "the one that crosses it");
            for pair in [[on, by], [by, on]] {
                assert_eq!(logged(&|| off_all(pair.into_iter(), band())), zero, "boxed");
            }
        });
    }

    /// **A segment along the axis over a wide box gives an offset that
    /// `toward` reads and logs**: the segment's projection off the axis
    /// only contains zero, so the quotient that places the nearest point
    /// is unbounded, and the offset holds every member's own depth and
    /// decides Positive under `DepthGapRead::Toward`. Red where
    /// the unbounded quotient is clamped as if it were a number: the
    /// offset then carries a decoration no margin reads, and `toward`
    /// logs nothing at the box lane where `f64` logs Positive. The two
    /// ends' boxes coincide in projection here, so it does not tell the
    /// whole run from the end `p`; the row below does.
    #[test]
    fn a_segment_along_the_axis_over_a_wide_box_logs_its_toward() {
        use geom_core::Sign;
        use geom_core::interval::Interval;
        use geom_core::test_support::RawEnds as _;
        let iv = Interval::from_bounds;
        let d = 1e-3;
        let axis = Around::Line(geom::Line {
            origin: Point3::new(iv(0.0, 0.0), iv(0.0, 0.0), iv(0.0, 0.0)),
            dir: geom_core::UnitVec3::along(Vec3::new(iv(0.0, 0.0), iv(0.0, 0.0), iv(1.0, 1.0))),
        });
        let at = |z| Point3::new(iv(0.25 - d, 0.25 + d), iv(-d, d), iv(z, z));
        let offset = nearest_offset(axis, at(5.0), at(7.0)).expect("an axis depth");
        let depth = offset.norm();
        for (a, b, c, e) in [
            (-d, 0.0, d, d),
            (d, -d, -d, 0.0),
            (0.0, d, 0.0, -d),
            (d, d, d, d),
        ] {
            let member = nearest_offset(z_axis(), p(0.25 + a, b, 5.0), p(0.25 + c, e, 7.0))
                .expect("an axis depth")
                .norm();
            assert!(
                depth.lo() <= member && member <= depth.hi(),
                "the member ({a}, {b}, {c}, {e}) at depth {member} lies in {depth:?}"
            );
        }
        let (unit, record) = geom_core::k_stats::detached(|| {
            geom_core::UnitVec3::new(offset, DepthGapRead::Toward, band())
        });
        assert!(unit.is_ok(), "the offset reads as a direction: {unit:?}");
        let logged: Vec<_> = record
            .recorded()
            .verdicts
            .iter()
            .map(|v| (v.predicate, v.sign))
            .collect();
        assert_eq!(
            logged,
            vec![(DepthGapRead::Toward.erased(), Sign::Positive)],
            "toward is logged"
        );
    }

    /// **A segment whose far end's box reaches nearer the axis than its
    /// near end's is read over its whole run.** Along the `z` axis, `p`'s
    /// box is `x ∈ 0.25 ± d` and `q`'s reaches from `0.25 − 10d` to
    /// `0.25 + d`, so the projection `w` straddles zero and the quotient
    /// is unbounded. A member from `p = (0.25 + d, 0)` to
    /// `q = (0.25 − 10d, 0)` has its nearest point at `q`, at depth
    /// `0.25 − 10d`, below every point of `p`'s own box. Red where the
    /// read over `[0, 1]` is narrowed to the end `p` at a wide box: the
    /// depth then reads `p`'s box alone and misses that member.
    #[test]
    fn a_segment_whose_far_box_reaches_nearer_the_axis_is_read_over_its_run() {
        use geom_core::interval::Interval;
        use geom_core::test_support::RawEnds as _;
        let iv = Interval::from_bounds;
        let d = 1e-3;
        let axis = Around::Line(geom::Line {
            origin: Point3::new(iv(0.0, 0.0), iv(0.0, 0.0), iv(0.0, 0.0)),
            dir: geom_core::UnitVec3::along(Vec3::new(iv(0.0, 0.0), iv(0.0, 0.0), iv(1.0, 1.0))),
        });
        let near = Point3::new(iv(0.25 - d, 0.25 + d), iv(-d, d), iv(5.0, 5.0));
        let far = Point3::new(iv(0.25 - 10.0 * d, 0.25 + d), iv(-d, d), iv(7.0, 7.0));
        let depth = nearest_offset(axis, near, far)
            .expect("an axis depth")
            .norm();
        for (a, c) in [(d, -10.0 * d), (-d, -10.0 * d), (0.0, 0.0), (d, d)] {
            let member = nearest_offset(z_axis(), p(0.25 + a, 0.0, 5.0), p(0.25 + c, 0.0, 7.0))
                .expect("an axis depth")
                .norm();
            assert!(
                depth.lo() <= member && member <= depth.hi(),
                "the member from x = {} to x = {} at depth {member} lies in {depth:?}",
                0.25 + a,
                0.25 + c
            );
        }
    }

    /// **A torus face's tube reads its core at its minor radius, and a
    /// disc across the hole reaches the core's distance at its centre.**
    /// Red where a tube's core depth is read through its whole `(ρ, t)`
    /// box, which reads `0.45·√2` and loses the nested tubes' gap, or
    /// where a disc's convex hull is read by its rim alone.
    #[test]
    fn a_core_depth_reads_a_tube_at_its_minor_radius_and_a_disc_at_its_centre() {
        let tube = Cover::tube(
            &geom::Frame::new(p(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            2.0,
            0.45,
        )
        .unwrap();
        assert_eq!(tube.range_about(&core(2.0)), (0.0, 0.45), "the tube");
        let disc = rim_about(p(0.0, 0.0, 0.0), 2.0).convex();
        assert!(disc.farthest_about(&core(2.0)) >= 2.0, "the disc's centre");
        assert_eq!(disc.farthest_about(&z_axis()), 2.0, "an axis reads the rim");
    }

    /// **A carrier's cover reads its level about its own site**: a ring
    /// torus or a horn sheet at its minor radius from its core, a sphere at its
    /// radius from its centre, a tube radius by its magnitude; a spindle's
    /// points come nearer its core, so it reads from zero. Red where a
    /// shell is read as its solid tube (every least reads zero), or
    /// where a spindle is given its tube's level.
    #[test]
    fn a_carriers_cover_reads_its_level_about_its_own_site() {
        let about = |surface: Surface<f64>| {
            let cover = surface.cover().expect("a bounded carrier");
            let site = cover.about()[0];
            cover.range_about(&site)
        };
        let torus = |major_radius, minor_radius| Surface::Torus {
            frame: geom::Frame::new(p(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            ring: geom::RingTorus::fixture(major_radius, minor_radius, geom_core::Tol::witness()),
        };
        // A torus holds a ring (`geom::RingTorus`); the horn and the
        // spindle are sheets' data.
        let sheet = |major_radius, minor_radius| Surface::Spindle {
            frame: geom::Frame::new(p(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            sheet: geom::SpindleSheet::fixture(
                major_radius,
                minor_radius,
                geom_core::Tol::witness(),
            ),
        };
        assert_eq!(about(torus(2.0, 0.5)), (0.5, 0.5), "a ring torus");
        assert_eq!(about(sheet(0.5, 0.5)), (0.5, 0.5), "a horn sheet");
        assert_eq!(about(sheet(0.4, 0.5)), (0.0, 0.5), "a spindle sheet");
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(p(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture(0.7, geom_core::Tol::witness()),
        };
        assert!(
            matches!(sphere.cover().unwrap().about()[..], [Around::Point(c)] if c.equals_exactly(p(0.0, 1.0, 0.0))),
            "a sphere is measured about its centre"
        );
        assert_eq!(about(sphere), (0.7, 0.7), "a sphere at its radius");
    }

    /// **Two nested tori's faces are apart in their core's depth**: tubes
    /// of minor radius 0.4 and 0.45 about one core, each face's cover its
    /// carrier's met with a chart patch, as the face cover reads it. The
    /// inner's greatest depth, 0.4, lies 0.05 below the outer's least.
    /// Red where either shell reads from zero: the tube's least depth
    /// about its core is 0, and the pair touches.
    #[test]
    fn nested_tori_are_apart_in_their_cores_depth() {
        let frame = geom::Frame::new(p(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0));
        let face = |minor: f64| {
            let carrier = Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(2.0, minor, geom_core::Tol::witness()),
            }
            .cover()
            .unwrap();
            let patch = Cover::patch(
                &frame,
                (2.0, minor),
                ParamWindow::new(0.0, 1.0),
                ParamWindow::new(-1.0, 1.0),
            )
            .unwrap();
            let cover = carrier.meet(patch);
            let depth = cover.about()[0];
            Read {
                cover,
                segments: Vec::new(),
                depths: vec![Proposed {
                    depth,
                    source: Source::Cover,
                }],
            }
        };
        let (inner, outer) = (face(0.4), face(0.45));
        assert_eq!(
            inner.cover.range_about(&core(2.0)),
            (0.4, 0.4),
            "the meet keeps the level"
        );
        // A core depth reads no point placement, so no face of the body
        // is resolved.
        let body = Body::<f64>::new();
        let f = FaceKey::default();
        assert!(
            apart_in_depth(
                (&body, f, &inner),
                (&body, f, &outer),
                swept(band()),
                band()
            ),
            "nested tubes 0.05 apart"
        );
        let touching = face(0.4);
        assert!(
            !apart_in_depth(
                (&body, f, &inner),
                (&body, f, &touching),
                swept(band()),
                band()
            ),
            "one tube against itself touches"
        );
    }

    /// **Two coaxial cylinder walls are apart in their axis's depth**:
    /// sheets of radius 1 and 1.05 over one height and azimuth, in one
    /// body. Each face's cover is its boundary's hull met with its
    /// carrier's wall, which reads its radius about its axis exactly. Red
    /// where the wall is dropped: the hull's least depth about the axis
    /// is its ball's, and the pair is left touching.
    #[test]
    fn coaxial_cylinder_walls_are_apart_in_their_axiss_depth() {
        use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let wall = |body: &mut Body<f64>, radius| {
            cyl_wall_sheet(
                body,
                CylFrame::canonical(radius),
                (0.2, 1.4),
                (0.0, 1.0),
                tol,
            )
        };
        let (a, b) = (wall(&mut body, 1.0), wall(&mut body, 1.05));
        let read = |f| face_read(&body, f, band()).expect("a wall is read");
        let (ra, rb) = (read(a), read(b));
        let axis = ra.cover.about()[0];
        assert!(
            matches!(axis, Around::Line(geom::Line { origin, dir }) if origin.equals_exactly(p(0.0, 0.0, 0.0)) && dir.get().cross(v(0.0, 0.0, 1.0)).norm() == 0.0),
            "about its axis: {axis:?}"
        );
        assert_eq!(ra.cover.range_about(&axis), (1.0, 1.0), "the inner wall");
        assert_eq!(rb.cover.range_about(&axis), (1.05, 1.05), "the outer wall");
        assert!(
            apart_in_depth((&body, a, &ra), (&body, b, &rb), swept(band()), band()),
            "walls 0.05 apart"
        );
    }

    /// **A chamfer and a flare round it are apart off the chamfer's line, and
    /// by no more than they are.** The chamfer runs from 1 off the axis at
    /// height 0.85 in to 0.8 at 1, and the flare out from its corner at height
    /// 0.9, which stands `g` off the chamfer square to it; about the axis the
    /// two depths overlap, and so do they along it. The gap clears past the
    /// pads and the band, and not at half of the pads, at none, or with the
    /// corner inside. Red where the cone's lines are not proposed, where one
    /// is read with the wrong sign, or where the pads are dropped.
    #[test]
    fn a_flare_round_a_chamfer_is_apart_off_the_chamfers_line() {
        let cone = |apex: f64, axis: f64, slope: f64, heights: (f64, f64)| {
            let frame = geom::Frame::new(p(0.0, 0.0, apex), v(0.0, 0.0, axis), v(1.0, 0.0, 0.0));
            // The rulings' lengths from the apex at the two heights.
            let length = |z: f64| (z - apex) * axis * (1.0 + slope * slope).sqrt();
            let along = ParamWindow::new(length(heights.0), length(heights.1));
            let cover =
                Cover::cone_between(&frame, geom::ConeSlope::fixture(slope), along).unwrap();
            let depths = cover.about().into_iter().map(cover_site).collect();
            Read {
                cover,
                segments: Vec::new(),
                depths,
            }
        };
        let chamfer = cone(1.6, -1.0, 4.0 / 3.0, (0.85, 1.0));
        // A radius of `(0.56 + g)/0.6` at height 0.9 puts the corner `g` off
        // the chamfer's line `0.6ρ + 0.8z = 1.28`.
        let flare = |g: f64| cone(0.9 - 6.0 * (0.56 + g) / 0.6, 1.0, 1.0 / 6.0, (0.9, 1.5));
        let band = band();
        let pads = 2.0 * sweep_pad_width(band).get();
        // The covers are given, and the reading asks the face its kind alone.
        let mut body = Body::<f64>::new();
        let f = crate::test_support_fixtures::cyl_wall_sheet(
            &mut body,
            crate::test_support_fixtures::CylFrame::canonical(1.0),
            (0.2, 1.4),
            (0.0, 1.0),
            Tol::witness(),
        );
        for (label, g, apart) in [
            ("0.04", 0.04, true),
            ("past the band", pads + 2.0 * band.escalate(), true),
            ("half the pads", 0.5 * pads, false),
            ("none", 0.0, false),
            ("inside", -0.04, false),
        ] {
            for turned in [false, true] {
                let (a, b) = (&chamfer, &flare(g));
                let (a, b) = if turned { (b, a) } else { (a, b) };
                assert_eq!(
                    apart_in_depth((&body, f, a), (&body, f, b), swept(band), band),
                    apart,
                    "{label}, flare first {turned}"
                );
            }
        }
    }

    /// **A cone's cover holds its face at every slope, its rims within the
    /// tolerance of the cone and no nearer.** A band between the radii 1 and
    /// 2 whose cone stands up to 0.9ε along the axis from the one its rims lie
    /// on. A wall 40ε inside either rim crosses it, and is not read apart; one
    /// 40ε outside is. The band's box holds its rims, whose radii the cover
    /// reads to a rounding and the tolerance.
    ///
    /// *Breaks if* a height read off a rim is multiplied by the slope: at
    /// slope 100 the crossing wall reads 90ε clear and the box is 90ε short.
    #[test]
    fn a_cones_cover_holds_a_face_whose_rims_stand_off_it_at_every_slope() {
        use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, seamless_cone_band_off};
        let tol = Tol::witness();
        let eps = tol.eps();
        let wall = |radius: f64| {
            let mut body = Body::<f64>::new();
            let frame = CylFrame::canonical(radius);
            let f = cyl_wall_sheet(&mut body, frame, (0.2, 1.4), (-1.5, 2.5), tol);
            let read = face_read(&body, f, band()).unwrap();
            (body, f, read)
        };
        let walls = [
            (1.0 + 40.0 * eps, false),
            (2.0 - 40.0 * eps, false),
            (1.0 - 40.0 * eps, true),
            (2.0 + 40.0 * eps, true),
        ]
        .map(|(radius, apart)| (radius, apart, wall(radius)));
        for slope in [1.0, 5.0, 34.0, 100.0, 400.0, 1e4] {
            for off in [0.0, 0.5, -0.5, 0.9, -0.9] {
                let (body, f) =
                    seamless_cone_band_off(off * eps, (0.0, slope), 1.0 / slope, 2.0 / slope, tol);
                let read = face_read(&body, f, band()).unwrap();
                let label = format!("slope {slope}, the cone {off} eps off");
                for (radius, apart, (other, w, rw)) in &walls {
                    for wall_first in [false, true] {
                        let (one, two) = ((&body, f, &read), (other, *w, rw));
                        let read = if wall_first {
                            apart_in_depth(two, one, swept(band()), band())
                        } else {
                            apart_in_depth(one, two, swept(band()), band())
                        };
                        assert_eq!(read, *apart, "{label}, a wall of {radius}");
                    }
                }
                let axis = read.cover.about()[0];
                let (near, far) = read.cover.range_about(&axis);
                let reach = read.cover.support(v(1.0, 0.0, 0.0));
                let slack = eps + 1e-14;
                assert!(
                    (near - 1.0).abs() < slack && (far - 2.0).abs() < slack,
                    "{label}: from {near} to {far} off the axis"
                );
                assert!((reach - 2.0).abs() < slack, "{label}: {reach} along x");
                let boxed = crate::boxes::face_box(&body, f, sweep_pad_width(band()).get(), band());
                assert!(
                    boxed.min_x <= -2.0
                        && 2.0 <= boxed.max_x
                        && boxed.min_y <= -2.0
                        && 2.0 <= boxed.max_y,
                    "{label}: the box {boxed:?}"
                );
            }
        }
    }

    /// **A pin in a bore cut askew is read apart from it.** A conical bore
    /// between two planes that lean by up to 0.7 of what its rulings do, so
    /// its rims are ellipses centred off the axis; a pin at 0.5 to 0.99 of
    /// the bore's least radius stands clear of it, and one between its least and its greatest does
    /// not.
    ///
    /// *Breaks if* a rim's distance off the axis is bounded with no regard to
    /// the cone it lies on: at slope 3 a rim whose least is 0.59 reads 0.08.
    #[test]
    fn a_pin_in_a_bore_cut_askew_is_apart_from_it() {
        use crate::test_support_fixtures::{CylFrame, cone_band_cut_askew, cyl_wall_sheet};
        let tol = Tol::witness();
        for slope in [0.3f64, 1.0, 3.0] {
            for lean in [0.0, 0.1, 0.3, 0.5, 0.7] {
                let cuts = [1.0 / slope, 2.0 / slope];
                let (bore, f) = cone_band_cut_askew(slope, lean / slope, cuts, tol);
                let read = face_read(&bore, f, band()).unwrap();
                let (least, most) = (1.0 / (1.0 + lean), 2.0 / (1.0 - lean));
                for (radius, apart) in [
                    (0.5 * least, true),
                    (0.8 * least, true),
                    (0.9 * least, true),
                    (0.99 * least, true),
                    (1.01 * least, false),
                    (0.95 * most, false),
                ] {
                    let mut pin = Body::<f64>::new();
                    let frame = CylFrame::canonical(radius);
                    let w = cyl_wall_sheet(&mut pin, frame, (0.2, 1.4), (-30.0, 30.0), tol);
                    let wall = face_read(&pin, w, band()).unwrap();
                    let read =
                        apart_in_depth((&bore, f, &read), (&pin, w, &wall), swept(band()), band());
                    assert_eq!(read, apart, "slope {slope}, lean {lean}, a pin of {radius}");
                }
            }
        }
    }

    /// **An ellipse's cover holds the ellipse**: about its own axis an
    /// ellipse of semi-axes 2 and 1 spans depths `[1, 2]`, and its cover
    /// bounds both ends. Red where the arc is read as its major circle,
    /// which puts the least depth at 2.
    #[test]
    fn an_ellipses_cover_holds_its_minor_vertices() {
        let carrier = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(p(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
        ));
        let (lo, hi) = carrier.cover().unwrap().range_about(&z_axis());
        assert!(lo <= 1.0, "the minor vertex: {lo}");
        assert!(hi >= 2.0, "the major vertex: {hi}");
    }

    /// A unit brick's top face (`z = 1`) restated on a cone whose apex
    /// stands at `apex`, about `axis`.
    fn coned_top(apex: Point3<f64>, axis: Vec3<f64>) -> (Body<f64>, FaceKey) {
        let tol = Tol::witness();
        let mut body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let top = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| {
                let (lo, hi) = super::super::face_reach(&body, f, band()).unwrap();
                lo.z == 1.0 && hi.z == 1.0
            })
            .expect("the top face");
        let key = body.get_face(top).unwrap().surface;
        *body.surface_mut(key).expect("its surface") = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(apex, axis, v(1.0, 0.0, 0.0)),
            geom::ConeSlope::fixture_half_angle(0.3),
        ));
        (body, top)
    }

    /// **A cone face's cover holds its apex where its loop may wind round
    /// the axis**: the unit square restated on a cone whose apex stands
    /// 5 above its centre reads, from that centre, a greatest depth past
    /// the apex's 5. Red where the apex is dropped from the hull. That a
    /// loop that closes in the chart leaves the apex out is
    /// `boxes::tests::the_cone_arm_boxes_the_frustum_not_the_widest_ring`.
    #[test]
    fn a_cone_face_holds_its_apex_where_its_loop_may_wind_round_the_axis() {
        let centre = Around::Point(p(0.5, 0.5, 1.0));
        let (body, top) = coned_top(p(0.5, 0.5, 6.0), v(0.0, 0.0, -1.0));
        let read = face_read(&body, top, band()).expect("a cone face is read");
        assert!(
            read.cover.farthest_about(&centre) >= 5.0,
            "the apex is held"
        );
    }

    /// **A bound that is not a number is no bound**, though `max` and
    /// `min` would drop it; and no piece gives none.
    #[test]
    fn a_poisoned_bound_is_no_bound() {
        assert_eq!(
            greatest([Some(1.0), Some(f64::NAN)].into_iter()),
            None,
            "NaN last"
        );
        assert_eq!(
            greatest([Some(f64::NAN), Some(1.0)].into_iter()),
            None,
            "NaN first"
        );
        assert_eq!(greatest([Some(1.0), None].into_iter()), None, "no claim");
        assert_eq!(greatest(std::iter::empty::<Option<f64>>()), None, "nothing");
        assert_eq!(
            greatest([Some(2.0), Some(1.0)].into_iter()),
            Some(2.0),
            "greatest"
        );
    }

    /// **A segment reads its nearest point, not its ends**: a chord
    /// passing 0.3 from the axis between ends 1 away.
    #[test]
    fn a_segment_reads_its_nearest_point() {
        let chord = Cover::segment(p(-1.0, 0.3, 0.0), p(1.0, 0.3, 5.0)).unwrap();
        let (lo, hi) = chord.range_about(&z_axis());
        assert!((lo - 0.3).abs() < 1e-15, "the axis: {lo}");
        assert!((hi - 1.09f64.sqrt()).abs() < 1e-15, "its ends: {hi}");
        let centre = Around::Point(p(0.0, 0.0, 2.5));
        assert!(
            (chord.nearest_about(&centre) - 0.3).abs() < 1e-15,
            "a centre"
        );
    }

    /// A read holding only `depths`.
    fn read_of(depths: Vec<Proposed<f64>>) -> Read<f64> {
        Read {
            cover: Cover::points(vec![p(0.0, 0.0, 0.0)]).unwrap(),
            segments: Vec::new(),
            depths,
        }
    }
    fn arc(c: Point3<f64>, n: Vec3<f64>, from: Point3<f64>, to: Point3<f64>) -> Proposed<f64> {
        Proposed {
            depth: Around::Line(geom::Line {
                origin: c,
                dir: geom_core::UnitVec3::along(n),
            }),
            source: Source::Arc(from, to),
        }
    }

    fn cover_site(depth: Around<f64>) -> Proposed<f64> {
        Proposed {
            depth,
            source: Source::Cover,
        }
    }

    fn dirs(a: &Read<f64>, b: &Read<f64>) -> Vec<Vec3<f64>> {
        across(a, b, band()).into_iter().map(|u| u.get()).collect()
    }

    fn holds(dirs: &[Vec3<f64>], want: Vec3<f64>) -> bool {
        dirs.iter().any(|d| d.cross(want).norm() < 1e-12)
    }

    /// **`across` at its degenerate inputs.** A half-disc's arc (its
    /// chord through the centre) and a scaled conic normal still propose
    /// the chord's normal in the conic's plane; an ellipse arc's is
    /// perpendicular to its chord, not its conjugate diameter; a closed
    /// rim and two coincident centres propose nothing; two parallel axes,
    /// their origins staggered along them, propose the line of centres and
    /// themselves.
    /// Red where the chord direction is read from the centre to the
    /// chord's midpoint, or the offset off an axis is not projected off
    /// it.
    #[test]
    fn across_reads_its_degenerate_inputs() {
        let empty = read_of(Vec::new());
        let z = v(0.0, 0.0, 3.0);
        let half = read_of(vec![arc(
            p(0.0, 0.0, 0.0),
            z,
            p(0.0, 1.0, 0.0),
            p(0.0, -1.0, 0.0),
        )]);
        assert_eq!(dirs(&half, &empty).len(), 1, "a half-disc proposes one");
        assert!(
            holds(&dirs(&half, &empty), v(1.0, 0.0, 0.0)),
            "its diameter's normal"
        );
        // An arc of the ellipse x²/4 + y² = 1 from (2, 0) to (0, 1): its
        // chord's normal is (1, 2), its midpoint's offset (1, 0.5).
        let ellipse = read_of(vec![arc(
            p(0.0, 0.0, 0.0),
            z,
            p(2.0, 0.0, 0.0),
            p(0.0, 1.0, 0.0),
        )]);
        assert!(
            holds(&dirs(&ellipse, &empty), v(1.0, 2.0, 0.0)),
            "the chord's normal"
        );
        let rim = read_of(vec![arc(
            p(0.0, 0.0, 0.0),
            z,
            p(1.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
        )]);
        assert!(
            dirs(&rim, &empty).is_empty(),
            "a closed rim proposes nothing"
        );
        let ball = |c| read_of(vec![cover_site(Around::Point(c))]);
        assert!(
            dirs(&ball(p(1.0, 2.0, 3.0)), &ball(p(1.0, 2.0, 3.0))).is_empty(),
            "coincident centres propose nothing"
        );
        let wall = |o, a| {
            read_of(vec![cover_site(Around::Line(geom::Line {
                origin: o,
                dir: a,
            }))])
        };
        let y = v(0.0, 1.0, 0.0);
        let parallel = dirs(
            &wall(p(0.0, 0.0, 0.0), geom_core::UnitVec3::along(y)),
            &wall(p(1.0, 0.7, 1.0), geom_core::UnitVec3::along(y * 2.0)),
        );
        assert_eq!(parallel.len(), 4, "two offsets and two axes");
        assert!(
            parallel[..2]
                .iter()
                .all(|d| d.cross(v(1.0, 0.0, 1.0)).norm() < 1e-12),
            "the line of centres, off the axes: {parallel:?}"
        );
    }

    /// **A far circle's proposed axis clears no gap inside the zero band,
    /// wherever its cap builds**: a planar cap on a short arc of a circle
    /// whose centre stands `far` from the arc
    /// ([`crate::test_support_fixtures::try_arc_cap`]), read by [`face_read`],
    /// proposes the circle's axis ([`Source::Arc`]); two short segments
    /// parallel to it beside the arc, `pad + m·ε` apart radially with `m`
    /// from `−5` to `12` by quarters, are read about that site, for `far`
    /// from `1e2` up to where the edge certificate refuses the arc (no
    /// built body holds it past there; at the default ε it refuses before
    /// the run's rounding reach). The oracle is the radial gap factored as
    /// `(p₂ − p₁)·(p₁ + p₂ − 2c)/(d₁ + d₂)` about the circle's stored
    /// centre, right to a few ulps of the gap itself. What it pins is the
    /// admission rule's promise: no gap whose exact margin is within the
    /// zero band clears. Red where the pads are dropped, or where the site
    /// is proposed anywhere but the circle's axis; past the certificate's
    /// size limit (probe B, without a body) a gap clears with none at
    /// `ε = 1e-12` from `far = 1e5`.
    #[test]
    fn a_far_circles_axis_clears_no_gap_inside_the_zero_band_wherever_its_cap_builds() {
        let tol = Tol::witness();
        let (band, eps) = (band(), tol.eps());
        let pad = 2.0 * sweep_pad_width(band).get();
        for far in [1e2, 3e2, 1e3, 3e3, 1e4, 3e4, 1e5, 3e5, 1e6, 3e6] {
            let (mut wrong, mut in_gap, mut cleared) = (0, 0, 0);
            let mut refused = false;
            for k in 0..12 {
                let phi = 0.1 + 0.53 * f64::from(k);
                let u = v(phi.cos(), phi.sin(), 0.0);
                let vertex = p(40.0 + 3.7 * f64::from(k), 7.0 - 1.1 * f64::from(k), 3.0);
                let c = vertex - u * far;
                let carrier =
                    geom::Curve3::circle(c, v(0.0, 0.0, 1.0), geom_core::Size::fixture(far), u);
                let w = 1.0 / far;
                // The certificate refuses a body on an arc past the kernel's
                // size limit, which no built body then holds.
                let Ok((body, cap)) =
                    crate::test_support_fixtures::try_arc_cap(carrier, (-w, w), Vec3::zero(), tol)
                else {
                    refused = true;
                    break;
                };
                let read = face_read(&body, cap, band).expect("a cap is read");
                let axis = read
                    .depths
                    .iter()
                    .find(|d| matches!(d.source, Source::Arc(..)))
                    .expect("the arc proposes its circle's axis")
                    .depth;
                let ladder = (-20..=48).map(|q| f64::from(q) * 0.25);
                for m in ladder.chain([50.0]) {
                    let p1 = vertex + v(0.3, -0.2, 0.0);
                    let p2 = p1 + u * (pad + m * eps);
                    let (d1, d2) = ((p1 - c).norm(), (p2 - c).norm());
                    let sum = v(
                        (p1.x - c.x) + (p2.x - c.x),
                        (p1.y - c.y) + (p2.y - c.y),
                        0.0,
                    );
                    let margin = (p2 - p1).dot(sum) / (d1 + d2) - pad;
                    if margin.abs() < 1e-20 {
                        continue;
                    }
                    let up = v(0.0, 0.0, 1.0);
                    let s1 = Cover::segment(p1 - up, p1 + up).unwrap();
                    let s2 = Cover::segment(p2 - up, p2 + up).unwrap();
                    let (hi, lo) = (s1.farthest_about(&axis), s2.nearest_about(&axis));
                    if clears(gap(hi, lo, swept(band)), band) {
                        cleared += 1;
                        if margin <= band.zero() {
                            wrong += 1;
                        } else if margin < band.escalate() {
                            in_gap += 1;
                        }
                    }
                }
            }
            assert!(
                !refused || far > 1e2,
                "eps {eps:e}: no cap on a circle of radius 100 builds"
            );
            assert_eq!(
                wrong, 0,
                "eps {eps:e}, far {far:e}: cleared {cleared}, of which {wrong} inside the zero \
                 band (and {in_gap} past it, inside the band's gap)"
            );
            if refused {
                break;
            }
            assert!(
                cleared > 0,
                "eps {eps:e}, far {far:e}: a gap of 50ε cleared nowhere"
            );
        }
    }
}
