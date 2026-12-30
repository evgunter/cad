//! **The kind a loft's wall is of** (`[surfaces]`: an analytic kind is
//! stored as what it is). A wall is the skin of its sections' pieces, and
//! where that locus is a kind of its own the loft stores the kind and not
//! the net ([`wall_kind`]). The question is put once per wall, after the
//! wall is cut at its sub-arc joints, of the pieces it joins: which kinds
//! the pieces could skin to is read off their segments' classes, and
//! whether they do is a margin per kind.
//!
//! **The verdict chooses a form, never the wall's locus**
//! (`[verdicts.consumers]`): only a decided yes takes the closed form. A
//! reading in the band, like a decided no, keeps the net, which is the wall
//! whichever way the reading would have gone, so at one loft nothing here
//! refuses. What the form does decide is what the closing merge can read:
//! it tells whether two planes are one, and leaves two nets apart. The
//! readings are taken in turn ([`read_in_turn_after`]), the net's last: the
//! record holds which form the wall took ([`LoftRead::WallKind`]) and no
//! reading that led there.
//!
//! **Over a box of lofts the form is one that every member stores.** A
//! reading that no split decides ([`Indeterminate::terminal_sliver`]) lies
//! in the band at every member, and each keeps its net. One that a narrower
//! box may decide holds members of both forms for all that is known, so
//! neither form is an answer, and the reading refuses
//! ([`super::LoftError::WallKindUndecided`]): a box that took the net there
//! would certify members that store a plane.
//!
//! **The plane** ([`is_plane`]) is the kind of a wall whose every piece is a
//! line. A slab from a line to a corner is the triangle of its three
//! points, which is one with nothing to read but its normal. That is the
//! direction of the wall's area vector, half the cross product of a slab's
//! diagonals, so the two readings that follow are lengths:
//!
//! - **It is flat** ([`LoftRead::WallFlat`]): no point of the wall stands
//!   off the plane. Through two sections the reading is the fourth
//!   corner's height over the plane of the other three (between sides of
//!   two lengths, the harmonic mean of the two heights that has), taken
//!   from the sections' directions and not from their corners: two parallel
//!   sides read zero at every scalar, however wide the box their sizes are
//!   held in. Through more sections it is each control point's height: the skin
//!   takes the sections' offsets from the plane to the net's by the one
//!   linear map that takes their points to its points.
//! - **It does not fold** ([`LoftRead::WallUnfolded`]): the skin runs
//!   forward over the plane everywhere, so the wall is the region its four
//!   sides bound. A flat skin that folds back over itself (a dart, a bow
//!   tie) covers no region of a plane once, and keeps its net.
//!
//! A flat two-section wall's four corners each stand a quarter of the reading
//! off the plane stored for it, which passes through their mean.
//!
//! **Walls that run on in one plane store one plane** ([`share_planes`]). A
//! wall that is thin one way states its normal no better than its corners'
//! rounding over that breadth, so two such planes, each true of its own wall,
//! can part by more than the band across the broader. Whether the walls are
//! one is therefore asked of the thin one's points, which are good to their
//! rounding, and the plane is the broadest wall's. A box that leaves open
//! whether a wall runs on refuses, as one that leaves open its kind does.
//!
//! **The plane's numbers carry every Zero that chose it** ([`Rests`]): it is
//! the wall's only while those heights are zero, which the frame itself says
//! nothing of (`[coincidence.structural]`).

use super::LoftRead;
use crate::strut::RimPiece;
use crate::swept::{SweptKind, Unit3, decide_reported};
use geom::{NurbsSurface, Surface};
use geom_core::k_stats::{AttemptEnd, Ended, Unanswered, read_in_turn_after};
use geom_core::linalg::{UnitVec3, UnitVec3Error};
use geom_core::scalar_map::{resting_on, slope_resting_on};
use geom_core::{
    Band, Decide, Indeterminate, Margin, MarginDiag, MarginKind, Point3, RigidMotion, Sign,
    SpanLocate as _, Vec3,
};
use std::collections::BTreeMap;
use std::sync::Arc;

/// **One section's piece of a wall**, as [`wall_kind`] reads it.
pub(super) struct SectionPiece<'a, T: Decide> {
    /// The piece's traversal in its sketch, or the corner that the section
    /// gives the wall for its rim.
    pub(super) rim: &'a RimPiece<T>,
    /// Its start and end, placed.
    pub(super) ends: [Point3<T>; 2],
    /// A line's direction, placed; `None` for an arc and for a corner.
    pub(super) run: Option<Unit3<T>>,
}

/// **A wall whose kind a narrower box may decide**: the reading that left
/// it open, `None` where that has no margin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct KindOpen(pub(super) Option<Indeterminate>);

/// **The analytic surface the wall over `pieces` is**, or `None` where its
/// net is its only form or the reading lies in the band. `pieces` are the wall's, in
/// stacking order, and `net` the skin through them. The surface's normal
/// runs as the net's does, out of the material.
pub(super) fn wall_kind<T: Decide>(
    pieces: &[SectionPiece<'_, T>],
    net: &NurbsSurface<T>,
    band: Band,
) -> Result<Option<Surface<T>>, KindOpen> {
    // A corner is a rim of a slab alone (`CornerRimDegree`): a wall ruled
    // from a line to it.
    if pieces.len() != 2 && pieces.iter().any(|p| p.rim.side().is_none()) {
        return Ok(None);
    }
    let lines: Option<Vec<Line<T>>> = pieces.iter().map(Line::of).collect();
    lines.map_or(Ok(None), |lines| plane_or_net(&lines, net, band))
}

/// Whether `ending` leaves the question to a narrower box: not where the
/// reading lies in the band at every loft that is read, one loft's point
/// margin or an enclosure in one sliver.
fn is_open(ending: &AttemptEnd) -> bool {
    match ending {
        AttemptEnd::Undecided(d) => !(d.terminal_sliver || d.margin.kind() == MarginKind::Value),
        AttemptEnd::Unsettled => true,
        AttemptEnd::Unread | AttemptEnd::Decided => false,
    }
}

/// The plane the wall over `lines` is, `None` for the net, the form chosen
/// at the reader door.
fn plane_or_net<T: Decide>(
    lines: &[Line<T>],
    net: &NurbsSurface<T>,
    band: Band,
) -> Result<Option<Surface<T>>, KindOpen> {
    let forms = [Form::Plane, Form::Net];
    let mut rests = Rests::default();
    let read: Result<_, core::convert::Infallible> =
        read_in_turn_after(LoftRead::WallKind, forms, |form, earlier| {
            let read = match form {
                Form::Plane => is_plane(lines, net, band, &mut rests),
                Form::Net if earlier.any(|ending, ()| is_open(ending)) => {
                    Err(AttemptEnd::Unsettled)
                }
                Form::Net => Ok(false),
            };
            Ok(read
                .map(|plane| {
                    if plane {
                        Sign::Positive
                    } else {
                        Sign::Negative
                    }
                })
                .map_err(|ending| Ended { ending, report: () }))
        });
    let Ok(read) = read;
    match read {
        Ok(Sign::Positive) => {}
        Ok(_) => return Ok(None),
        Err(Unanswered::Escalated { escalation, .. }) => return Err(KindOpen(Some(escalation))),
        Err(Unanswered::Unrecorded { .. }) => return Err(KindOpen(None)),
    }
    match the_plane(lines, band) {
        Ok(plane) => Ok(Some(Surface::Plane {
            frame: rests.mark(geom::Frame::of_motion(&plane), net.control()),
        })),
        Err(e) => unreachable!("the reading that answered minted this plane: {e:?}"),
    }
}

/// The forms a wall of lines can take, in the order they are read.
#[derive(Clone, Copy)]
enum Form {
    Plane,
    Net,
}

/// A section's line piece, or the corner it gives the wall.
struct Line<T: Decide> {
    ends: [Point3<T>; 2],
    /// A line's direction and length, `None` for a corner.
    along: Option<(Vec3<T>, T)>,
}

impl<T: Decide> Line<T> {
    fn of(piece: &SectionPiece<'_, T>) -> Option<Self> {
        let along = match piece.rim {
            RimPiece::Corner(_) => None,
            RimPiece::Side(seg) => {
                let SweptKind::Line { stride } = seg.kind.get() else {
                    return None;
                };
                Some((piece.run?.get(), stride.length()))
            }
        };
        Some(Self {
            ends: piece.ends,
            along,
        })
    }
}

/// **The plane through the wall over `lines`**, whatever stands off it: the
/// wall's area vector its normal, the corners' mean its origin, the first
/// line its chart's `u`.
fn the_plane<T: Decide>(lines: &[Line<T>], band: Band) -> Result<RigidMotion<T>, UnitVec3Error> {
    // Twice the slabs' area vectors over the diagonals that lever them,
    // so the vector normalized is a height.
    let (mut area, mut lever) = (Vec3::zero(), T::zero());
    for slab in lines.windows(2) {
        let (near, far) = (&slab[0], &slab[1]);
        let rising = far.ends[1] - near.ends[0];
        let falling = far.ends[0] - near.ends[1];
        area = area + rising.cross(falling);
        lever = lever + rising.norm() + falling.norm();
    }
    let normal = UnitVec3::new(area / lever, LoftRead::WallNormal, band)?;

    let corners: Vec<Point3<T>> = lines.iter().flat_map(|l| l.ends).collect();
    let from = corners[0];
    let mean = corners
        .iter()
        .fold(Vec3::zero(), |sum, &p| sum + (p - from))
        / T::integer(corners.len());
    let first = lines
        .iter()
        .find(|l| l.along.is_some())
        .unwrap_or_else(|| unreachable!("a wall has a side on one section at least"));
    let along = first.ends[1] - first.ends[0];
    RigidMotion::from_aim_and_reference(from + mean, normal, along, LoftRead::WallFrame, band)
        .map_err(|e| e.error)
}

/// **What the plane rests on**: the readings of it that came out Zero.
///
/// A proof over the plane's numbers answers for all of them. A slope of the
/// numbers is known only along a parameter that opens none of the heights:
/// where a point leaves the plane the wall is a net, whose locus no plane
/// moves as. A height whose slope is the rounding of how fast the points
/// that it is read from move opens none ([`Decide::still_beside`]). A fold
/// that opens leaves the wall in its plane, so it takes no slope away.
struct Rests<T> {
    zeros: Vec<MarginDiag>,
    heights: Vec<T>,
}

impl<T> Default for Rests<T> {
    fn default() -> Self {
        Self {
            zeros: Vec::new(),
            heights: Vec::new(),
        }
    }
}

impl<T: Decide> Rests<T> {
    /// `frame` marked with all of it, the heights read from `points`.
    fn mark(self, frame: geom::Frame<T>, points: &[Point3<T>]) -> geom::Frame<T> {
        let marked = self.zeros.into_iter().fold(frame, |f, z| resting_on(&f, z));
        self.heights.into_iter().fold(marked, |f, gap| {
            let gap = points
                .iter()
                .flat_map(|p| [p.x, p.y, p.z])
                .fold(gap, Decide::still_beside);
            slope_resting_on(&f, gap)
        })
    }

    /// Whether `height` over the plane is none.
    fn flat(&mut self, height: T, band: Band) -> Result<bool, AttemptEnd> {
        let read = decide_reported(LoftRead::WallFlat, Margin::of(height), band)?;
        if read.sign == Sign::Zero {
            self.zeros.push(read.margin);
            self.heights.push(height);
        }
        Ok(read.sign == Sign::Zero)
    }

    /// Whether the skin does not run back over the plane, by `height`.
    fn forward(&mut self, height: Margin<T>, band: Band) -> Result<bool, AttemptEnd> {
        let read = decide_reported(LoftRead::WallUnfolded, height, band)?;
        if read.sign == Sign::Zero {
            self.zeros.push(read.margin);
        }
        Ok(read.sign != Sign::Negative)
    }
}

/// **One plane for the plane walls of a loop that run on in it**
/// ([`LoftRead::WallRunsOn`]). `kinds` and `nets` are the loop's, by segment
/// and slab.
///
/// Every wall reached from the broadest, up, down or along the loop, through
/// walls that run on in its plane is read against that plane, never against
/// the wall it was reached by: so nothing adds up along a run. A wall runs on
/// where none of its points stands off the plane and it faces along it. The
/// broadest of what is left goes next. A wall read in the band keeps its own
/// plane, and the closing merge asks of the two.
///
/// **Over a box each wall stores what every member's does.** Which wall is
/// broadest is a choice between planes that are one, so it is selected and
/// not decided ([`broadest_plane`]). Where a narrower box may decide that a
/// wall runs on, some members store the run's plane and others the wall's
/// own, and the kind is open.
///
/// # Errors
///
/// The segment and slab of the wall that a box leaves open.
pub(super) fn share_planes<T: Decide>(
    kinds: &mut [Vec<Option<Surface<T>>>],
    nets: &[Vec<Arc<NurbsSurface<T>>>],
    band: Band,
) -> Result<(), ((usize, usize), KindOpen)> {
    let breadth = |q: usize, s: usize| {
        let ([nu, nv], net) = (<[usize; 2]>::from(nets[q][s].control_counts()), &nets[q][s]);
        let at = |i: usize, j: usize| net.control()[i * nv + j];
        let rising = at(nu - 1, nv - 1) - at(0, 0);
        let falling = at(0, nv - 1) - at(nu - 1, 0);
        rising.cross(falling).norm() / (rising.norm() + falling.norm())
    };
    let mut left: Vec<(f64, usize, usize)> = Vec::new();
    // The walls that no run has yet taken, each with its own plane's frame.
    let mut own: BTreeMap<(usize, usize), geom::Frame<T>> = BTreeMap::new();
    for (q, column) in kinds.iter().enumerate() {
        for (s, kind) in column.iter().enumerate() {
            if let Some(Surface::Plane { frame }) = kind {
                let size = breadth(q, s).without_tangent().middle();
                left.push((size.unwrap_or(0.0), s, q));
                own.insert((s, q), *frame);
            }
        }
    }
    left.sort_by(|a, b| b.0.total_cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let around = kinds.len();
    for (_, s, q) in left {
        let Some(frame) = own.remove(&(s, q)) else {
            continue;
        };
        let from = nets[q][s].control();
        let mut run = BTreeMap::from([((s, q), (frame, Rests::default()))]);
        let mut reached = vec![(q, s)];
        while let Some((q, s)) = reached.pop() {
            let beside = [
                (q, s + 1),
                (q, s.wrapping_sub(1)),
                ((q + 1) % around, s),
                ((q + around - 1) % around, s),
            ];
            for (q, s) in beside {
                let Some(&stood) = own.get(&(s, q)) else {
                    continue;
                };
                let facing = stood.axis().dot(frame.axis()) * breadth(q, s);
                let read = runs_on(&frame, nets[q][s].control(), facing, band);
                if let Some(rests) = read.map_err(|open| ((q, s), open))? {
                    own.remove(&(s, q));
                    run.insert((s, q), (stood, rests));
                    reached.push((q, s));
                }
            }
        }
        if run.len() == 1 {
            continue;
        }
        let one = broadest_plane(
            run.iter()
                .map(|(&(s, q), &(frame, _))| (breadth(q, s), frame)),
        );
        for ((s, q), (_, rests)) in run {
            let points = [from, nets[q][s].control()].concat();
            kinds[q][s] = Some(Surface::Plane {
                frame: rests.mark(one, &points),
            });
        }
    }
    Ok(())
}

/// **The plane of the broadest of `walls`**, the first of several, charted
/// as the first wall is: its origin that wall's own dropped onto the plane,
/// its `u` that wall's turned into it.
///
/// The normal and the height are selected ([`Real::select_le_zero`]): one
/// member's are the broadest wall's, and a box over which more than one may
/// be broadest holds what each says, which differs by little since the
/// planes are one. The walls' charts may stand and turn anywhere in it, so
/// the chart is one that no selection moves.
///
/// [`Real::select_le_zero`]: geom_core::Real::select_le_zero
fn broadest_plane<T: Decide>(
    mut walls: impl Iterator<Item = (T, geom::Frame<T>)>,
) -> geom::Frame<T> {
    let Some((mut breadth, first)) = walls.next() else {
        unreachable!("a run holds the wall it is read from")
    };
    let height = |f: &geom::Frame<T>| (f.origin() - first.origin()).dot(f.axis());
    let (mut normal, mut up) = (first.axis(), T::zero());
    for (size, frame) in walls {
        let more = size - breadth;
        breadth = more.select_le_zero(breadth, size);
        normal = Vec3::select(more, normal, frame.axis());
        up = more.select_le_zero(up, height(&frame));
    }
    geom::Frame::new(first.origin() + normal * up, normal, first.u_ref())
}

/// Whether the wall of control points `points` lies in the plane of `frame`
/// and faces along it (`facing`, the cosine at its own breadth), with what
/// that rests on; `None` where it does not, or lies in the band.
///
/// # Errors
///
/// Where a narrower box may decide it.
fn runs_on<T: Decide>(
    frame: &geom::Frame<T>,
    points: &[Point3<T>],
    facing: T,
    band: Band,
) -> Result<Option<Rests<T>>, KindOpen> {
    let mut rests = Rests::default();
    let read: Result<_, core::convert::Infallible> =
        read_in_turn_after(LoftRead::WallRunsOn, [true, false], |joins, earlier| {
            if !joins {
                let open = earlier.any(|ending, ()| is_open(ending));
                return Ok(if open {
                    Err(Ended {
                        ending: AttemptEnd::Unsettled,
                        report: (),
                    })
                } else {
                    Ok(Sign::Negative)
                });
            }
            let mut readings = Readings::default();
            for &p in points {
                let height = (p - frame.origin()).dot(frame.axis());
                readings.take(rests.flat(height, band));
            }
            readings.take(rests.forward(Margin::of(facing), band));
            Ok(readings
                .answer()
                .map(|yes| if yes { Sign::Positive } else { Sign::Negative })
                .map_err(|ending| Ended { ending, report: () }))
        });
    let Ok(read) = read;
    match read {
        Ok(Sign::Positive) => Ok(Some(rests)),
        Ok(_) => Ok(None),
        Err(Unanswered::Escalated { escalation, .. }) => Err(KindOpen(Some(escalation))),
        Err(Unanswered::Unrecorded { .. }) => Err(KindOpen(None)),
    }
}

/// **Every reading that a plane needs, as one answer**: a decided no among
/// them answers for the rest, at every member of a box; then one in the
/// band at every member, which leaves no member a yes; then one left open.
#[derive(Default)]
struct Readings {
    no: bool,
    undecided: Option<AttemptEnd>,
}

impl Readings {
    fn take(&mut self, read: Result<bool, AttemptEnd>) {
        match read {
            Ok(holds) => self.no |= !holds,
            Err(end) => {
                if self
                    .undecided
                    .is_none_or(|had| is_open(&had) && !is_open(&end))
                {
                    self.undecided = Some(end);
                }
            }
        }
    }

    fn answer(self) -> Result<bool, AttemptEnd> {
        match (self.no, self.undecided) {
            (true, _) => Ok(false),
            (false, None) => Ok(true),
            (false, Some(end)) => Err(end),
        }
    }
}

/// Whether the wall over `lines` is the plane through it (module docs), or
/// how the reading ended undecided. A plane's Zeros are left in `rests`.
fn is_plane<T: Decide>(
    lines: &[Line<T>],
    net: &NurbsSurface<T>,
    band: Band,
    rests: &mut Rests<T>,
) -> Result<bool, AttemptEnd> {
    let motion = match the_plane(lines, band) {
        Ok(motion) => motion,
        Err(UnitVec3Error::Escalated(margin)) => return Err(margin.into()),
        // A wall too thin to have a normal, at every member.
        Err(UnitVec3Error::Degenerate | UnitVec3Error::UnderflowedLength) => return Ok(false),
        Err(UnitVec3Error::NonFiniteLength) => return Err(AttemptEnd::Unsettled),
    };
    let (origin, n) = (motion.origin(), motion.w().get());

    let mut readings = Readings::default();
    // The control rows the wall's two sides run on, each side's points in
    // stacking order: through two sections, the sections' own ends.
    let sides: [Vec<Point3<T>>; 2] = match lines {
        [near, far] => {
            // The diagonals are parallel to the plane, so a side falls by
            // what the other rises, `h = L₀·d₀·n = −L₁·d₁·n`, and the fourth
            // corner stands `2h` off the plane of the rest.
            let (Some((d0, l0)), Some((d1, l1))) = (near.along, far.along) else {
                // The triangle of a line and a corner.
                return Ok(true);
            };
            let area = (d0 - d1).dot(n) * l0 * l1 * T::integer(2);
            readings.take(rests.flat(area / (l0 + l1), band));
            [0, 1].map(|side| vec![near.ends[side], far.ends[side]])
        }
        _ => {
            for &p in net.control() {
                readings.take(rests.flat((p - origin).dot(n), band));
            }
            let (nu, nv) = net.control_counts();
            [0, nu - 1].map(|row| net.control()[row * nv..(row + 1) * nv].to_vec())
        }
    };

    // The skin's Jacobian over the plane is `(across × along)·n`, a sum of
    // these products with coefficients that are never negative: the chord
    // between the sides at control row `i`, whose basis function is of
    // degree `p` on knots `i ..= i + p + 1`, across step `j` of either
    // side, whose function is of degree `p − 1` on knots
    // `j + 1 ..= j + p + 1`. A pair that shares no knot span has none.
    let p = net.knot_values_v().degree();
    for (i, (&a, &b)) in sides[0].iter().zip(&sides[1]).enumerate() {
        let across = b - a;
        let width = across.norm();
        for side in &sides {
            for (j, step) in side.windows(2).enumerate() {
                if !(j < i + p && i <= j + p) {
                    continue;
                }
                let height = Margin::over_lever(across.cross(step[1] - step[0]).dot(n), width);
                readings.take(rests.forward(height, band));
            }
        }
    }
    readings.answer()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::{Interval, Real, Tol};

    type P = [f64; 3];

    /// The kind read of the degree-1 wall through line pieces with these
    /// ends, given as each section's start and end.
    fn read(sections: &[[P; 2]]) -> Option<Surface<f64>> {
        let point = |p: P| Point3::new(p[0], p[1], p[2]);
        let lines: Vec<Line<f64>> = sections
            .iter()
            .map(|&[a, b]| {
                let step = point(b) - point(a);
                Line {
                    ends: [point(a), point(b)],
                    along: (a != b).then(|| (step / step.norm(), step.norm())),
                }
            })
            .collect();
        let band = Band::linear(Tol::witness()).unwrap();
        plane_or_net(&lines, &net(sections), band).unwrap()
    }

    /// The Bézier net whose columns are the sections' ends: of degree one
    /// in `u` and of one less than their number in `v`.
    fn net(sections: &[[P; 2]]) -> NurbsSurface<f64> {
        use geom_core::spline::KnotVector;
        let bezier = |p: usize| {
            let knots = [vec![0.0; p + 1], vec![1.0; p + 1]].concat();
            KnotVector::clamped(knots, p).unwrap()
        };
        let control: Vec<Point3<f64>> = [0, 1]
            .iter()
            .flat_map(|&end| {
                sections
                    .iter()
                    .map(move |s| Point3::new(s[end][0], s[end][1], s[end][2]))
            })
            .collect();
        let weights = vec![1.0; control.len()];
        NurbsSurface::new(bezier(1), bezier(sections.len() - 1), control, weights).unwrap()
    }

    fn eps() -> f64 {
        Tol::witness().eps()
    }

    /// The plane's normal runs as the net's does, `S_u × S_v`, through the
    /// corners' mean.
    #[test]
    fn a_rectangle_is_the_plane_its_net_faces_along() {
        let wall = [
            [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
            [[0.0, 0.0, 1.0], [2.0, 0.0, 1.0]],
        ];
        let Some(Surface::Plane { frame }) = read(&wall) else {
            panic!("a rectangle is a plane")
        };
        let (o, n) = (frame.origin(), frame.axis());
        assert_eq!([o.x, o.y, o.z], [1.0, 0.0, 0.5]);
        assert_eq!([n.x, n.y, n.z], [0.0, -1.0, 0.0]);
    }

    /// A wall whose area is past the format is neither kind: no reading of
    /// it was taken.
    #[test]
    fn a_wall_past_the_format_is_left_open() {
        let far = 1e200;
        let (a, b) = ([0.0, 0.0, 0.0], [far, 0.0, 0.0]);
        let (c, d) = ([0.0, 0.0, far], [far, 0.0, far]);
        let line = |p: P, q: P| Line {
            ends: [p, q].map(|p| Point3::new(p[0], p[1], p[2])),
            along: Some((Vec3::new(1.0, 0.0, 0.0), far)),
        };
        let band = Band::linear(Tol::witness()).unwrap();
        let read = plane_or_net(&[line(a, b), line(c, d)], &net(&[[a, b], [c, d]]), band);
        assert!(read.is_err(), "{read:?}");
    }

    /// A slab from a line to a corner, on either section, is the plane of
    /// its three points, facing along its net.
    #[test]
    fn a_line_to_a_corner_is_the_plane_of_its_three_points() {
        let (a, b, tip) = ([0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.5, 0.0, 1.0]);
        for (wall, normal) in [([[a, b], [tip; 2]], -1.0), ([[tip; 2], [a, b]], 1.0)] {
            let Some(Surface::Plane { frame }) = read(&wall) else {
                panic!("a triangle is a plane")
            };
            let (n, u) = (frame.axis(), frame.u_ref());
            assert_eq!([n.x, n.y, n.z], [0.0, normal, 0.0]);
            assert_eq!([u.x, u.y, u.z], [1.0, 0.0, 0.0]);
        }
    }

    /// [`LoftRead::WallFlat`] through two sections is the fourth corner's
    /// height over the plane of the other three: a plane inside the band's
    /// zero, a net in the band and past it.
    #[test]
    fn the_fourth_corner_is_read_in_band_widths() {
        for (widths, flat) in [
            (0.5, true),
            (0.99, true),
            (1.01, false),
            (9.9, false),
            (10.1, false),
        ] {
            for corner in 0..4 {
                let mut wall = [
                    [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
                    [[0.0, 0.0, 1.0], [2.0, 0.0, 1.0]],
                ];
                wall[corner / 2][corner % 2][1] = widths * eps();
                assert_eq!(
                    read(&wall).is_some(),
                    flat,
                    "corner {corner}, {widths} widths"
                );
            }
        }
    }

    /// Through three sections, [`LoftRead::WallFlat`] is every control
    /// point's height: a net in the band and past it.
    #[test]
    fn a_bent_wall_through_three_sections_is_no_plane() {
        for (widths, flat) in [(0.0, true), (0.5, true), (5.0, false), (20.0, false)] {
            let bow = widths * eps();
            let wall = [
                [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
                [[0.0, bow, 1.0], [2.0, bow, 1.0]],
                [[0.0, 0.0, 2.0], [2.0, 0.0, 2.0]],
            ];
            assert_eq!(read(&wall).is_some(), flat, "{widths} widths");
        }
    }

    /// Every control point is read: a wall that bends on one side alone is
    /// no plane, whichever side. The side bends out and back in by as much,
    /// so the plane through the wall stays where it was, and the other side
    /// lies in it.
    #[test]
    fn a_wall_bent_on_one_side_is_no_plane() {
        for side in [0, 1] {
            let mut wall = [0.0, 1.0, 2.0, 3.0].map(|z| [[0.0, 0.0, z], [2.0, 0.0, z]]);
            wall[1][side][1] = 40.0 * eps();
            wall[2][side][1] = -40.0 * eps();
            assert!(read(&wall).is_none(), "side {side}");
        }
    }

    /// Both sides are read for a fold: one that goes back on itself while
    /// the other runs forward folds the skin beside it.
    #[test]
    fn a_wall_folded_on_one_side_is_no_plane() {
        for side in [0, 1] {
            let mut wall = [0.0, 1.0, 2.0].map(|z| [[0.0, 0.0, z], [2.0, 0.0, z]]);
            wall[1][side][2] = -1.0;
            assert!(read(&wall).is_none(), "side {side}");
        }
    }

    /// [`LoftRead::WallUnfolded`]: a flat skin that turns back over itself
    /// keeps its net, and one that only narrows to a point is a plane.
    #[test]
    fn a_folded_wall_is_no_plane() {
        let near = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
        let rows: [(&str, Vec<[P; 2]>, bool); 5] = [
            (
                "a triangle",
                vec![near, [[0.0, 0.0, 0.0], [1.0, 0.0, 1.0]]],
                true,
            ),
            (
                "a trapezoid",
                vec![near, [[-1.0, 0.0, 1.0], [4.0, 0.0, 1.0]]],
                true,
            ),
            // The far side leans under the near one's line.
            (
                "a dart",
                vec![near, [[0.5, 0.0, 3.0], [0.8, 0.0, -1.0]]],
                false,
            ),
            (
                "a bow tie",
                vec![near, [[2.0, 0.0, 1.0], [0.5, 0.0, 1.0]]],
                false,
            ),
            // The middle section steps back past the first.
            (
                "a wall that doubles back",
                vec![
                    near,
                    [[0.0, 0.0, -1.0], [2.0, 0.0, -1.0]],
                    [[0.0, 0.0, 3.0], [2.0, 0.0, 3.0]],
                ],
                false,
            ),
        ];
        for (what, wall, is_plane) in rows {
            assert_eq!(read(&wall).is_some(), is_plane, "{what}");
        }
    }

    /// [`LoftRead::WallNormal`]: a wall with no area to speak of has no
    /// plane.
    #[test]
    fn a_wall_of_no_width_is_no_plane() {
        let wall = [
            [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
            [[0.0, 0.0, eps()], [2.0, 0.0, eps()]],
        ];
        assert!(read(&wall).is_none());
    }

    /// **Parallel sides are flat at an enclosure, however wide their
    /// lengths are held**: the reading is off the directions, which are
    /// one, and never off the difference of two wide corners.
    #[test]
    fn parallel_sides_of_wide_length_are_a_plane_at_an_enclosure() {
        let wide = |lo: f64, hi: f64| Interval::from_bounds(lo, hi);
        let at = Interval::from_f64;
        let run = Vec3::new(at(0.6), at(0.8), at(0.0));
        let line = |z: f64| {
            let length = wide(1.0, 1.25);
            let a = Point3::new(at(0.0), at(0.0), at(z));
            Line {
                ends: [a, a + run * length],
                along: Some((run, length)),
            }
        };
        let flat = net(&[
            [[0.0, 0.0, 0.0], [0.6, 0.8, 0.0]],
            [[0.0, 0.0, 1.0], [0.6, 0.8, 1.0]],
        ])
        .fixture_at(at);
        let band = Band::linear(Tol::witness()).unwrap();
        let kind = plane_or_net(&[line(0.0), line(1.0)], &flat, band);
        assert!(matches!(kind, Ok(Some(Surface::Plane { .. }))));
    }

    /// Two unit lines a metre apart, the far one turned by `turn` in the
    /// sections' plane: the fourth corner stands about `turn` off the rest.
    fn turned_over(turn: Interval) -> Result<Option<Surface<Interval>>, KindOpen> {
        let at = Interval::from_f64;
        let line = |z: f64, d: Vec3<Interval>| {
            let a = Point3::new(at(0.0), at(0.0), at(z));
            Line {
                ends: [a, a + d],
                along: Some((d, at(1.0))),
            }
        };
        let lines = [
            line(0.0, Vec3::new(at(1.0), at(0.0), at(0.0))),
            line(1.0, Vec3::new(at(1.0), turn, at(0.0))),
        ];
        let flat = net(&[
            [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
            [[0.0, 0.0, 1.0], [1.0, 0.0, 1.0]],
        ])
        .fixture_at(at);
        plane_or_net(&lines, &flat, Band::linear(Tol::witness()).unwrap())
    }

    /// **Over a box a wall takes a form only where every member does**: a
    /// box of flat members is a plane, one of bent members a net, one whose
    /// members all lie in the band a net, and one that holds a flat member
    /// beside a bent one refuses. *Red where* the net answers for a reading
    /// that a narrower box may decide: the drive then certifies a member
    /// that stores a plane.
    #[test]
    fn a_box_of_both_kinds_refuses() {
        let e = eps();
        let over = |lo: f64, hi: f64| turned_over(Interval::from_bounds(lo * e, hi * e));
        assert!(matches!(over(-0.1, 0.1), Ok(Some(Surface::Plane { .. }))));
        assert!(matches!(over(1e3, 1e6), Ok(None)));
        assert!(matches!(over(4.0, 5.0), Ok(None)), "in the band throughout");
        for (lo, hi) in [(-1e3, 1e3), (0.0, 1e6), (0.0, 5.0), (5.0, 1e3)] {
            let open = over(lo, hi).expect_err("a flat and a bent member");
            let source = open.0.expect("a reading with a margin");
            assert!(!source.terminal_sliver, "a split decides it");
        }
    }

    /// **A decided no answers for a reading left open**, at every member: a
    /// wall whose one control point is far off its plane is a net, whatever
    /// a wide one reads. *Red where* the first open reading ends the search.
    #[test]
    fn a_bent_wall_is_a_net_beside_an_open_reading() {
        let mut readings = Readings::default();
        readings.take(Err(AttemptEnd::Unsettled));
        readings.take(Ok(false));
        readings.take(Err(AttemptEnd::Unsettled));
        assert_eq!(readings.answer(), Ok(false));
        let mut readings = Readings::default();
        readings.take(Err(AttemptEnd::Unsettled));
        readings.take(Ok(true));
        readings.take(Err(AttemptEnd::Unread));
        assert_eq!(readings.answer(), Err(AttemptEnd::Unread));
    }
}
