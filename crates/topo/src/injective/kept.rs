//! **Each cell's presentation, kept while the walk still reads the cell**
//! ([`KeptCells`]). A split halves one cell of its pair, so each child
//! reads the other cell again, unchanged, near the same shared cell; and
//! one cell meets several partners. Presenting is most of what a
//! certificate costs, so the walk keeps what it presented.

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use super::{
    Band, Boundary, Cache, FacePoses, Interval, Map, Origin, Piece, Poses, Presentation, Presented,
    Surface, Unpresented, VertexKey, Zero, present,
};

/// **What one window's cells were presented as, for one question.**
///
/// **What a presentation is a function of**, each part of [`present`]'s
/// arguments, and how it is held:
/// - the rectangle, the near edges and the near vertices: the key
///   ([`Asked`]);
/// - the surface, the boundary, whether the window is the whole patch, the
///   face's poses and the band: one for every cell of a window in a
///   question, so kept once, with the store ([`Of`]). A piece that is not
///   of them all is another store's: presented afresh and not kept, and a
///   fault of the caller's that a debug build stops at;
/// - the [`super::Local`] and the ball: functions of the rectangle and the
///   window (`clearance::piece_of`), as `clearance::LocalMemo` holds the
///   one by the same key. A piece whose local boundary is another
///   rectangle's (a grown one, [`super::strip`]) must meet no store: today
///   [`super::certify_cells`] alone hands one on, for the walk's own cells;
/// - the edge it is presented toward: a piece with one is read afresh.
///
/// The store lives in one walk ([`crate::clearance`]'s `LocalMemo`), which
/// borrows its windows throughout: nothing kept is read after a window has
/// changed, and the addresses [`Of`] holds stay the windows' own. What a
/// kept presentation reads of its own rectangle ([`Cache`]) is kept with
/// it.
///
/// **How much is kept.** What the last level of the walk read or presented
/// and this one ([`KeptCells::age`]). A pair of this level holds a cell its
/// parent did, on the last one, unless the split made it, so what is
/// dropped is asked again only where an older cell comes back near another
/// partner. A cell is presented once for each set of edges and vertices it
/// is asked near, which its partners choose: a pair's own set, and, for a
/// pair near two shared edges, each of the two alone
/// ([`super::parted_at_one_edge`]). So what is kept is at most three
/// presentations for each side of each pair read over two levels, those that
/// were taken down past the depth budget during them among them
/// (`clearance`'s `FINE_BY_LEVEL`): a pair going down ends no level, and what it
/// read is kept as long as anything that its level read. The question's pair
/// budget bounds them all.
#[derive(Default)]
pub(crate) struct KeptCells {
    // kept-result: free — addresses
    of: OnceCell<Of>,
    this: RefCell<Level>,
    last: RefCell<Level>,
}

/// What every presentation in a store is of: the window's surface, boundary
/// and poses, by address, whether it is the whole patch, and the band.
#[derive(Clone, Copy, PartialEq)]
struct Of {
    surface: *const Surface<Interval>,
    boundary: *const Boundary,
    poses: *const FacePoses,
    whole: bool,
    band: Band,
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
    ///
    /// `poses` draws on its face's poses ([`Poses::of`]), as the walk's
    /// certificate makes it; one that offers none ([`Poses::none`]) is
    /// another ask, and no store's.
    pub(super) fn present<'h>(
        &self,
        piece: &Piece<'h>,
        near_edges: &[usize],
        near_vertices: &[VertexKey],
        band: Band,
        poses: &'h Poses<'_>,
    ) -> Result<Presentation<'h>, Unpresented> {
        let afresh = || present(piece, near_edges, near_vertices, band, poses);
        let of = Of {
            surface: piece.surface,
            boundary: piece.boundary,
            poses: poses.face,
            whole: piece.whole,
            band,
        };
        let one = *self.of.get_or_init(|| of) == of;
        debug_assert!(one, "a store holds one window's cells, for one question");
        if piece.toward.is_some() || !one {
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
            rows::hold(&got, afresh);
            return got;
        }
        if let Some(kept) = self.last.borrow_mut().remove(&asked) {
            let got = kept.on(piece.surface, poses);
            #[cfg(test)]
            rows::hold(&got, afresh);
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
        let dropped = self.last.replace(this);
        #[cfg(test)]
        rows::dropped(dropped.len());
        drop(dropped);
    }
}

/// A presentation, less the surfaces it borrows.
enum Kept {
    Unpresented(Unpresented),
    Vacuous,
    Of(Box<KeptPiece>),
    Pair(Box<KeptPiece>, Box<KeptPiece>),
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
            Ok(Presentation::Of(p)) => Self::Of(Box::new(piece(p)?)),
            Ok(Presentation::Pair(p, q)) => Self::Pair(Box::new(piece(p)?), Box::new(piece(q)?)),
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
pub(crate) mod rows;
