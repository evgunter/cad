//! **Each cell's presentation, kept while the walk still reads the cell**
//! ([`KeptCells`]). A split halves one cell of its pair, so each child
//! reads the other cell again, unchanged, near the same shared cell; and
//! one cell meets several partners. Presenting is most of what a
//! certificate costs, so the walk keeps what it presented.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use super::{
    Band, Cache, Interval, Map, Origin, Piece, Poses, Presentation, Presented, Surface,
    Unpresented, VertexKey, Zero, present,
};

/// **What one window's cells were presented as, for one question.**
///
/// **What a presentation is a function of** ([`present`]'s arguments):
/// - `piece`'s face, surface, whole-patch flag and boundary, the band and
///   the face's poses: the window's and the question's, one for every cell
///   a store is asked for, since a store is one window's;
/// - `piece`'s rectangle, and its [`super::Local`] and ball, which the walk
///   reads off the rectangle and the window alone
///   (`clearance::piece_of`): keyed by the rectangle's bits;
/// - the near edges and vertices, in order: keyed as they are;
/// - the edge it is presented toward: a piece with one is read afresh, as
///   is every piece that is no cell of the walk's. Only
///   [`super::certify_cells`] hands a store on, so a grown piece
///   ([`super::strip`]), whose local boundary is another rectangle's, never
///   meets one.
///
/// Nothing a presentation reads changes while the question runs, so what is
/// kept cannot go stale. What a kept one reads of its own rectangle
/// ([`Cache`]) is kept with it.
///
/// **How much is kept.** What the last level of the walk read or presented
/// and this one ([`KeptCells::age`]). A pair of this level holds a cell its
/// parent did, on the last one, unless the split made it, so what is
/// dropped is asked again only where an older cell comes back near another
/// partner. It is at most a presentation for each cell of two levels' pairs.
#[derive(Default)]
pub(crate) struct KeptCells {
    this: RefCell<Level>,
    last: RefCell<Level>,
}

type Level = BTreeMap<Asked, Rc<Kept>>;

/// What tells one window's presentations apart ([`KeptCells`]).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Asked {
    /// The rectangle's bits, `u` then `v`.
    cell: [u64; 4],
    edges: Vec<usize>,
    vertices: Vec<VertexKey>,
}

impl KeptCells {
    /// [`present`], taken once for a cell and what it is near.
    pub(super) fn present<'h>(
        &self,
        piece: &Piece<'h>,
        near_edges: &[usize],
        near_vertices: &[VertexKey],
        band: Band,
        poses: &'h Poses<'_>,
    ) -> Result<Presentation<'h>, Unpresented> {
        let afresh = || present(piece, near_edges, near_vertices, band, poses);
        if piece.toward.is_some() {
            return afresh();
        }
        let asked = Asked {
            cell: [piece.u.0, piece.u.1, piece.v.0, piece.v.1].map(f64::to_bits),
            edges: near_edges.to_vec(),
            vertices: near_vertices.to_vec(),
        };
        let mut this = self.this.borrow_mut();
        if let Some(kept) = this.get(&asked) {
            let got = kept.on(piece.surface, poses);
            #[cfg(test)]
            rows::hold(&got, kept.posed(), afresh);
            return got;
        }
        if let Some(kept) = self.last.borrow_mut().remove(&asked) {
            let got = kept.on(piece.surface, poses);
            #[cfg(test)]
            rows::hold(&got, kept.posed(), afresh);
            this.insert(asked, kept);
            return got;
        }
        let got = afresh();
        #[cfg(test)]
        rows::presented();
        if let Some(kept) = Kept::of(&got, piece.surface, poses) {
            this.insert(asked, Rc::new(kept));
        }
        got
    }

    /// The walk goes on to its next level: what this one did not read is
    /// dropped.
    pub(crate) fn age(&self) {
        let this = core::mem::take(&mut *self.this.borrow_mut());
        *self.last.borrow_mut() = this;
    }
}

/// A presentation, less the surfaces it borrows.
enum Kept {
    Unpresented(Unpresented),
    Vacuous,
    Of(KeptPiece),
    Pair(KeptPiece, KeptPiece),
    Sectors(Vec<KeptPiece>),
}

/// A [`Presented`], less the surface it borrows.
struct KeptPiece {
    /// The face's pose it is read in, by place in
    /// [`super::FacePoses`]'s list; `None` on the stored chart.
    pose: Option<usize>,
    map: Map,
    x: (f64, f64),
    y: (f64, f64),
    zero: Zero,
    corner: bool,
    cache: Cache,
    origin: Option<Origin>,
}

impl Kept {
    /// Whether a piece is read in a pose.
    #[cfg(test)]
    fn posed(&self) -> bool {
        match self {
            Self::Unpresented(_) | Self::Vacuous => false,
            Self::Of(p) => p.pose.is_some(),
            Self::Pair(p, q) => p.pose.is_some() || q.pose.is_some(),
            Self::Sectors(ps) => ps.iter().any(|p| p.pose.is_some()),
        }
    }

    /// `got`, to keep; `None` where a piece borrows a surface that is
    /// neither the face's nor one of its poses', which none does.
    fn of(
        got: &Result<Presentation<'_>, Unpresented>,
        own: &Surface<Interval>,
        poses: &Poses<'_>,
    ) -> Option<Self> {
        let piece = |p: &Presented<'_>| {
            let Presented {
                surface,
                map,
                x,
                y,
                zero,
                corner,
                cache,
                origin,
            } = p;
            let pose = if core::ptr::eq(*surface, own) {
                None
            } else {
                Some(poses.face.place_of(surface)?)
            };
            Some(KeptPiece {
                pose,
                map: *map,
                x: *x,
                y: *y,
                zero: zero.clone(),
                corner: *corner,
                cache: cache.clone(),
                origin: *origin,
            })
        };
        Some(match got {
            Err(why) => Self::Unpresented(why.clone()),
            Ok(Presentation::Vacuous) => Self::Vacuous,
            Ok(Presentation::Of(p)) => Self::Of(piece(p)?),
            Ok(Presentation::Pair(p, q)) => Self::Pair(piece(p)?, piece(q)?),
            Ok(Presentation::Sectors(ps)) => {
                Self::Sectors(ps.iter().map(piece).collect::<Option<_>>()?)
            }
        })
    }

    /// The presentation, on the face's own surface or its poses'.
    fn on<'h>(
        &self,
        own: &'h Surface<Interval>,
        poses: &'h Poses<'_>,
    ) -> Result<Presentation<'h>, Unpresented> {
        let piece = |k: &KeptPiece| Presented {
            surface: k.pose.map_or(own, |i| poses.face.surface_at(i)),
            map: k.map,
            x: k.x,
            y: k.y,
            zero: k.zero.clone(),
            corner: k.corner,
            cache: k.cache.clone(),
            origin: k.origin,
        };
        Ok(match self {
            Self::Unpresented(why) => return Err(why.clone()),
            Self::Vacuous => Presentation::Vacuous,
            Self::Of(p) => Presentation::Of(Box::new(piece(p))),
            Self::Pair(p, q) => Presentation::Pair(Box::new(piece(p)), Box::new(piece(q))),
            Self::Sectors(ps) => Presentation::Sectors(ps.iter().map(piece).collect()),
        })
    }
}

#[cfg(test)]
#[path = "kept_rows.rs"]
mod rows;
