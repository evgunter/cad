//! **Whether two flat faces that face each other lie over each other**, read
//! by the faces themselves, as seen along the first one's normal
//! ([`super::wall_clearance`]).
//!
//! Two readings, each of which says one thing or nothing:
//!
//! - [`Facing::over`]: some point of the one is shown to lie over the inside
//!   of the other. It proposes a few points ([`planar_interior_point`] and the
//!   corners), so two faces it says nothing of may share a place. It is asked
//!   of the operand, so that a thin wall is refused as one before any face
//!   moves, whatever a door would say of the body.
//! - [`Facing::parted`]: no point of the one lies over the other. Two regions
//!   share a place where their outlines meet, or where one lies inside the
//!   other and then holds its outline. So it asks that every two edges stand
//!   apart, and that a corner of each stands outside the other: a round floor
//!   that has moved under the ring round it crosses none of its edges. The way
//!   that a point is carried along the normal onto the other's plane is a
//!   backstop, for two planes tilted by more than the band.
//!
//! Two faces whose outlines touch are neither: a pocket drawn as wide as the
//! housing over it.
//!
//! The census has the same argument for two faces on one plane
//! ([`crate::census`]'s `in_plane`, and `planar_interiors_meet` for `over`).
//! There a pair stands to the other's plane, an edge pair is parted in space,
//! and a curved edge is read by its whole cover. Here the two planes stand
//! apart, all is read in projection, and curved edges are halved, since a round
//! floor may come as near a round foot as it likes
//! (`work/censusread/two-flat-faces-side-by-side-are-read-by-two-copies-of-one-argument.md`).

use std::collections::VecDeque;

use geom::cover::{Cover, ParamWindow};
use geom_brep::PlaneDesc;
use geom_core::k_stats::{Answered, AttemptEnd, Wanting, ask_of_several};
use geom_core::ladder::Refusal;
use geom_core::{Band, Decide, Indeterminate, Point3, SpanLocate, UnitVec3, Vec3};

use super::ShellRead;
use crate::body::Body;
use crate::census::edge_line;
use crate::contain::{ContainError, FaceContainment, contfp};
use crate::cover::{edge_cover, edge_cover_over, edge_end_point};
use crate::entity::{EdgeKey, EntityId, FaceKey};
use crate::face_normal::face_plane;
use crate::live::proven;
use crate::separating::ranges_apart;
use crate::stands::planar_interior_point;

/// How many pairs of pieces two edges may be read by. Two that run side by
/// side take some for each piece that is flat to within their gap; two that
/// touch take them all.
// work-bound: cap — the two edges are not shown apart, and the shell refuses the pair as too near
const PIECE_PAIRS: usize = 1 << 12;

/// Two flat faces and where they stand to each other.
pub(super) struct Facing<'b, T: geom_core::Real> {
    body: &'b Body<T>,
    faces: [FaceKey; 2],
    planes: [PlaneDesc<T>; 2],
    band: Band,
}

/// Why two faces were not shown to part.
#[derive(Clone, Copy, Debug)]
pub(super) enum NotParted {
    /// They touch or lie over each other, or the pieces ran out.
    Meet,
    /// A reading did not decide.
    Undecided(Indeterminate),
}

/// One edge of a face, or a part of one.
#[derive(Clone)]
struct Piece<T: geom_core::Real> {
    /// Topo's reading of where it is ([`edge_cover`]).
    cover: Cover<T>,
    ends: (Point3<T>, Point3<T>),
    /// What a curved one is halved on; a straight one is read whole.
    curve: Option<(geom::Curve3<T>, (T, T))>,
}

/// A box in plan: its range along each of two axes.
type Extent<T> = [(T, T); 2];

/// An outline as [`Facing::parted`] reads it.
struct Outline<T: geom_core::Real> {
    edges: Vec<(Piece<T>, Extent<T>)>,
    /// The box of them all.
    reach: Extent<T>,
    /// A corner of the outer loop.
    corner: Point3<T>,
}

impl<T: Decide + SpanLocate> Piece<T> {
    /// `edge` of `body`. `None` where it has no cover.
    fn of(body: &Body<T>, edge: EdgeKey) -> Option<Self> {
        let view = body.proven_edge(edge);
        let at = |he| edge_end_point(body, edge, he, "a half-edge");
        let curve = view.certified().filter(|_| edge_line(body, edge).is_none());
        Some(Self {
            // cover-reader: refuses — an edge's cover is parted from the other face's edges: a looser one asks more of the pair and refuses walls that clear
            cover: edge_cover(body, edge).ok()?,
            ends: (at(view.record().he_plus), at(view.record().he_minus)),
            curve: curve.map(|c| (c.carrier().clone(), c.params())),
        })
    }

    /// What it is read by next: a curved one's two halves.
    fn parts(&self) -> Option<Vec<Self>> {
        let Some((carrier, (t0, t1))) = &self.curve else {
            return Some(vec![self.clone()]);
        };
        let mid = geom::mid_param(*t0, *t1);
        let (half, (start, end)) = (carrier.eval(mid), self.ends);
        [(*t0, mid, (start, half)), (mid, *t1, (half, end))]
            .into_iter()
            .map(|(from, to, ends)| {
                // cover-reader: refuses — as the whole edge's, of its half
                let cover = edge_cover_over(carrier, ParamWindow::new(from, to), ends).ok()?;
                let curve = Some((carrier.clone(), (from, to)));
                Some(Self { cover, ends, curve })
            })
            .collect()
    }

    /// The ways across it and along it, square to `n`.
    fn axes(&self, n: Vec3<T>) -> [UnitVec3<T>; 2] {
        let across = UnitVec3::along(n.cross(self.ends.1 - self.ends.0));
        [across, UnitVec3::along(across.get().cross(n))]
    }

    /// Whether the two are shown apart as seen along `n`, on a line across
    /// or along one of them. Two straight ones that share no point are parted
    /// by one of those.
    fn apart(&self, other: &Self, from: Point3<T>, n: Vec3<T>, band: Band) -> bool {
        [self, other].into_iter().any(|side| {
            side.axes(n).into_iter().any(|axis| {
                let along = |p: &Self| p.cover.range_along(from, axis.get());
                ranges_apart(along(self), along(other), 0.0, band)
            })
        })
    }
}

impl<'b, T: geom_brep::ScalarLanes> Facing<'b, T> {
    /// Two flat `faces` of `body`.
    #[track_caller]
    pub(super) fn of(body: &'b Body<T>, faces: [FaceKey; 2], band: Band) -> Self {
        Self {
            body,
            faces,
            planes: faces.map(|face| {
                face_plane(body, face)
                    .unwrap_or_else(|| unreachable!("{face:?} is read only where it is flat"))
            }),
            band,
        }
    }

    /// Where `p`, a point of the face `i`, stands against the other, seen
    /// along the first one's normal.
    fn placed(&self, i: usize, p: Point3<T>) -> Result<FaceContainment, ContainError> {
        let (n, onto) = (self.planes[0].normal, self.planes[1 - i]);
        let climb = (onto.origin - p).dot(onto.normal) / n.dot(onto.normal);
        let (face, q) = (self.faces[1 - i], p + n * climb);
        contfp(self.body, face, onto.normal, q, self.band)
    }

    /// Each edge of the face `i` with the point that it starts at, the outer
    /// loop's first.
    fn edges(&self, i: usize) -> Vec<(EdgeKey, Point3<T>)> {
        let cycles = self.body.proven_face(self.faces[i]).cycles();
        cycles
            .flat_map(|(_, cycle)| cycle)
            .map(|he| {
                let h = proven(&self.body.half_edges, he, EntityId::HalfEdge);
                let start =
                    (self.body).linked_vertex_point(h.start, EntityId::HalfEdge(he), "start");
                (h.edge, start)
            })
            .collect()
    }

    /// **Whether some point of the one is shown inside the other** (module
    /// docs). It leaves nothing on the record: a pair that it says nothing of
    /// is read again where it has moved.
    pub(super) fn over(&self) -> bool {
        let (over, _) = Wanting::reading(
            "a point shown inside both faces answers whatever another is, and with none the pair \
             is read on the cavity",
            || {
                (0..2).any(|i| {
                    let offered = planar_interior_point(self.body, self.faces[i], self.band);
                    let middle = offered.ok().and_then(|offered| offered.at);
                    let corners = self.edges(i).into_iter().map(|(_, start)| start);
                    (middle.into_iter().chain(corners))
                        .any(|p| matches!(self.placed(i, p), Ok(FaceContainment::In)))
                })
            },
        );
        over
    }

    /// The outline of the face `i`, its boxes along `axes`. `None` where an
    /// edge has no cover.
    fn outline(&self, i: usize, axes: &[Vec3<T>; 2]) -> Option<Outline<T>> {
        let bounds = self.edges(i);
        let &(_, corner) = bounds.first()?;
        let mut edges = Vec::with_capacity(bounds.len());
        for (edge, _) in bounds {
            let piece = Piece::of(self.body, edge)?;
            let reach = axes.map(|axis| piece.cover.range_along(self.planes[0].origin, axis));
            edges.push((piece, reach));
        }
        let hull = |axis: usize| {
            (edges.iter().map(|(_, reach)| reach[axis]))
                .reduce(|(lo, hi), (l, h)| (lo.min(l), hi.max(h)))
        };
        Some(Outline {
            reach: [hull(0)?, hull(1)?],
            corner,
            edges,
        })
    }

    /// Whether two edges are shown apart, the curved ones cut in halves for
    /// as long as they need it.
    fn edges_part(&self, a: &Piece<T>, b: &Piece<T>) -> Result<(), NotParted> {
        let (from, n) = (self.planes[0].origin, self.planes[0].normal);
        let mut work = VecDeque::from([(a.clone(), b.clone())]);
        let mut read = 0;
        while let Some((x, y)) = work.pop_front() {
            read += 1;
            let (apart, left) = Wanting::reading(
                "a line that parts two pieces answers, and with none their halves are read",
                || x.apart(&y, from, n, self.band),
            );
            if apart {
                continue;
            }
            let straight = x.curve.is_none() && y.curve.is_none();
            let halves = if straight || read >= PIECE_PAIRS {
                None
            } else {
                x.parts().zip(y.parts())
            };
            let Some((xs, ys)) = halves else {
                return Err(left.rests().map_or(NotParted::Meet, NotParted::Undecided));
            };
            for x in &xs {
                work.extend(ys.iter().map(|y| (x.clone(), y.clone())));
            }
        }
        Ok(())
    }

    /// **Whether the two faces are shown to share no place** (module docs).
    ///
    /// # Errors
    ///
    /// [`NotParted`].
    pub(super) fn parted(&self) -> Result<(), NotParted> {
        let answer = ask_of_several(
            ShellRead::FacesPart,
            || self.shown_parted().map(|()| Answered::<_, ()>::bare(true)),
            |refused| match refused {
                NotParted::Undecided(source) => AttemptEnd::Undecided(*source),
                NotParted::Meet => AttemptEnd::Unsettled,
            },
            |refused| match refused {
                NotParted::Undecided(source) => NotParted::Undecided(source.a_split_may_decide()),
                NotParted::Meet => NotParted::Meet,
            },
        );
        answer.map(|_| ())
    }

    fn outlines(&self) -> Option<[Outline<T>; 2]> {
        let geom::Surface::Plane { frame } = self.body.face(self.faces[0])?.surface().ok()? else {
            return None;
        };
        let axes = [frame.u_ref(), frame.axis().cross(frame.u_ref())];
        Some([self.outline(0, &axes)?, self.outline(1, &axes)?])
    }

    fn apart(&self, a: &Extent<T>, b: &Extent<T>) -> bool {
        let (part, _) = Wanting::reading(
            "boxes apart answer, and with none what they hold is read",
            || (a.iter().zip(b)).any(|(&a, &b)| ranges_apart(a, b, 0.0, self.band)),
        );
        part
    }

    fn shown_parted(&self) -> Result<(), NotParted> {
        let [a, b] = self.outlines().ok_or(NotParted::Meet)?;
        if self.apart(&a.reach, &b.reach) {
            return Ok(());
        }
        for (x, of_x) in &a.edges {
            if self.apart(of_x, &b.reach) {
                continue;
            }
            for (y, of_y) in &b.edges {
                if !self.apart(of_x, of_y) {
                    self.edges_part(x, y)?;
                }
            }
        }
        for (i, outline) in [&a, &b].into_iter().enumerate() {
            match self.placed(i, outline.corner) {
                Ok(FaceContainment::Out) => {}
                Ok(_) => return Err(NotParted::Meet),
                Err(refused) => {
                    return Err(match refused.refusal() {
                        Ok(Refusal::Margin(source)) => NotParted::Undecided(source),
                        _ => NotParted::Meet,
                    });
                }
            }
        }
        Ok(())
    }
}
