//! **A curved edge of a planar loop read piece by piece** — the boundary
//! reading the in-plane walk ([`super::containment`]) runs on a carrier
//! with no closed-form foot, a spiric oval's arc ([`super::spiric_arc`])
//! and a spline's ([`super::spline_arc`]), and the ray crossing count it
//! runs on a carrier with no closed-form ray intersection, a spline's.
//!
//! Both readings subdivide the arc's parameter window and certify each
//! piece from what its carrier says over the piece's own window: a ball
//! holding the piece, with a point of the arc in it, for the boundary
//! reading ([`PiecedArc`]); and whether a ray crosses the piece, for the
//! count ([`PiecedCrossing`]). A piece that settles neither way is halved, until
//! it is as short as the boundary reading reads ([`PiecedArc::contact`]),
//! [`MAX_DEPTH`], or [`geom_core::bisect`]'s piece budget.
//! The boundary reading is its own walk over that ball cover, not
//! [`geom::Curve3::point_walk`]: a piece's ball is what the carrier says
//! over the piece, tighter than the walk's speed-bound reach, and its
//! question is where the point sits (an end, on, clear), not a distance. A
//! reading that runs out of depth or budget is not a reading in the
//! band: the walk names it as the edge it could not cross
//! ([`super::containment::Uncrossable`]).

pub(crate) use crate::rows::ArcRows;
use geom_core::bisect::{Step, bisect};
use geom_core::ladder::{Answering, Climb, Evidence, Refusal, Rung, climb};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Sign, Vec3};

use crate::validate::decide;

/// How many times a piece is halved before a reading gives up on it:
/// past the point where `f64` can halve a window of a few units at all
/// (its parameters are then neighbouring floats), so the depth never
/// binds before the arithmetic does. The ray count reaches it only where
/// a crossing sits within the band of a halving point or the ray grazes
/// the arc; the boundary reading, whose pieces stop at a fraction of the
/// band ([`FINEST`]), only on a carrier whose bounds outrun `2⁶⁰` band
/// widths.
// work-bound: unsettled — two faces on one carrier that are not shown apart are glued as if they met (`one_carrier::stand`); elsewhere the contact refuses, and a ray's count is left to another ray (work/scalar/a-reached-cap-picks-whether-two-faces-are-glued-and-how-a-rest-is-recorded)
pub(crate) const MAX_DEPTH: u32 = 60;

/// **How fine the boundary reading halves a piece that may hold a point at
/// `q`**: until its ball is not shown longer than this fraction of the band's
/// escalation threshold K·ε, about ε/800.
///
/// It refuses and never answers: a piece left so, with no point of it shown
/// within ε, is in band. The points shown stand within that length of every
/// point of their pieces, so what it leaves in band is an arc whose nearest
/// point stands under ε by less than about a part in a million where the arc
/// runs smoothly there, and by less than about a part in 800 where its nearest
/// point is a corner.
///
/// Over a box a ball's length holds the coordinates' own width, and no halving
/// takes that away. A piece no longer than it is not shown longer than any
/// fraction of the band, and the halving stops there.
///
/// A walk that refuses at ε on a straight run reads some 400 pieces of its
/// 4096 (`a_point_at_the_threshold_refuses_in_band` holds it under 512). An
/// arc that turns about `q` just past ε can spend them all, and is refused.
const FINEST: f64 = 1.0 / 8192.0;

/// A walk that stopped on a piece past [`MAX_DEPTH`]: no answer.
struct TooDeep;

/// A ball holding a piece of the arc, and a point of the arc in it.
pub(crate) struct PieceBall<T: geom_core::Real> {
    pub(crate) center: Point3<T>,
    pub(crate) reach: T,
    pub(crate) on: Point3<T>,
    /// The carrier's parameter at `on`, where the pieces are cut by number
    /// (a spline's); `None` on a carrier that inverts in closed form.
    pub(crate) at: Option<f64>,
}

/// The ray `q + d·t`, `t > 0`, in the loop's plane: `side` is the
/// in-plane unit normal to `d`.
#[derive(Clone, Copy)]
pub(crate) struct Ray<T: geom_core::Real> {
    pub(crate) q: Point3<T>,
    pub(crate) d: Vec3<T>,
    pub(crate) side: Vec3<T>,
}

/// **An arc its carrier reads piece by piece.** The two readings are
/// provided; a carrier states its pieces and what it certifies of each.
pub(crate) trait PiecedArc<T: Decide> {
    /// A piece of the arc's parameter window.
    type Piece;

    /// The arc's two end points.
    fn ends(&self) -> [Point3<T>; 2];

    /// The pieces the whole arc is read from.
    fn roots(&self) -> Vec<Self::Piece>;

    /// How many halvings made `piece`.
    fn depth(piece: &Self::Piece) -> u32;

    /// A piece's two halves.
    fn halves(&self, piece: Self::Piece) -> [Self::Piece; 2];

    /// A ball holding the piece, and a point of the arc in it.
    fn ball(&self, piece: &Self::Piece) -> PieceBall<T>;

    /// **Where `q` sits against the arc.** `End` within the band of an
    /// end; `On` within the band of a point of the arc, both ends decided
    /// clear of `q`; `Off` once every piece's ball is definitely clear of
    /// `q`. A placement on the arc's own ball cover, not a clearance by
    /// the carrier's reach ([`geom::Curve3::clear_of`]): `On` is an
    /// answer, so the walk goes on past its first in-band piece.
    ///
    /// The ends are the piece walk's premise, not rungs beside it: `On`
    /// says `q` is clear of both ends, so an end read in band blocks it.
    /// The two ends are one ladder ([`climb`], [`Answering::Any`]: either
    /// end decided at `q` is `End`), and the walk runs only where both
    /// ends are decided clear.
    ///
    /// # Errors
    ///
    /// An end read in band where the other end is not decided at `q`:
    /// [`ArcRefusal::Escalated`], the ends' kept reading ranked
    /// ([`Evidence`]: a poisoned margin a limit). Else, where no piece
    /// places `q` definitely, the walk's kept reading ranked:
    /// [`ArcRefusal::Escalated`] for a piece whose ball is within the
    /// band's coincidence threshold settled neither way, carrying the
    /// margin it was read on (a poisoned one a limit, ahead of every
    /// margin in band); else [`ArcRefusal::Unsettled`] where a piece
    /// outlasts the depth or the piece budget before its ball is within
    /// the band.
    fn contact<N: geom_core::decision::Names>(
        &self,
        q: Point3<T>,
        rows: ArcRows<N>,
        band: Band,
    ) -> Result<ArcHit, ArcRefusal> {
        // any-climb: pin — an_end_in_band_blocks_the_walk_but_not_the_other_end
        let ends = climb(Answering::Any, self.ends(), |end| {
            match decide(rows.end(), Margin::norm3(q - end), band) {
                Ok(Sign::Zero) => Rung::Answers(ArcHit::End),
                Ok(_) => Rung::Passes,
                Err(diag) => Rung::kept(N::erase(diag)).map_kept(ArcRefusal::Escalated),
            }
        });
        match ends {
            Climb::Answered { answer, .. } => Ok(answer),
            Climb::Undecided(why) => Err(why),
            Climb::Passed => self.pieces_contact(q, rows, band),
        }
    }

    /// The piece walk of [`Self::contact`]: a point of the arc within the
    /// band of `q` answers `On`, every piece clear reads `Off`, and
    /// otherwise what the leaves no reading settled kept refuses, ranked
    /// ([`Evidence`]).
    ///
    /// **`On` is of the arc's nearest point, wherever the halving falls.** A
    /// piece's own point stands up to its reach from the piece's nearest, so
    /// a piece as short as the band can hold a point at `q` and show one that
    /// is not. So a piece whose ball is shown to reach within the coincidence
    /// threshold of `q` is halved past the band, to [`FINEST`]. One whose ball
    /// is not shown to is left in band at the band's own length. `On` is only
    /// ever a point of the arc shown at `q`, and `Off` every piece's ball shown
    /// clear.
    fn pieces_contact<N: geom_core::decision::Names>(
        &self,
        q: Point3<T>,
        rows: ArcRows<N>,
        band: Band,
    ) -> Result<ArcHit, ArcRefusal> {
        let mut kept = Evidence::default();
        let walk = bisect(self.roots(), |p| {
            let b = self.ball(&p);
            let mut read = None;
            let mut may_be_on = false;
            match decide(
                rows.clear(),
                Margin::of((q - b.center).norm() - b.reach),
                band,
            ) {
                Ok(Sign::Positive) => return Step::Settled,
                Ok(_) => may_be_on = true,
                Err(diag) => read = Some(diag),
            }
            match geom_core::k_stats::decide_reported(
                rows.on(),
                Margin::of((q - b.on).norm()),
                band,
            ) {
                Ok(geom_core::Decided {
                    sign: Sign::Zero,
                    margin,
                    ..
                }) => return Step::Stop(OnEdgeAt { margin, near: b.at }),
                Ok(_) => {}
                Err(diag) => read = Some(diag),
            }
            let leaf = |size: T| decide(rows.leaf(), Margin::of(size), band);
            let short = matches!(leaf(b.reach), Ok(Sign::Zero))
                && !(may_be_on
                    && matches!(leaf(b.reach / T::from_f64(FINEST)), Ok(Sign::Positive)));
            if short {
                match read {
                    Some(diag) => kept.keep(
                        Refusal::Margin(N::erase(diag)),
                        ArcRefusal::Escalated(N::erase(diag)),
                    ),
                    None => kept.unsettled(ArcRefusal::Unsettled),
                }
                return Step::Settled;
            }
            if Self::depth(&p) >= MAX_DEPTH {
                kept.unsettled(ArcRefusal::Unsettled);
                return Step::Settled;
            }
            Step::Halve(self.halves(p))
        });
        match walk {
            Ok(Some(on)) => return Ok(ArcHit::On(on)),
            Ok(None) => {}
            Err(_) => kept.unsettled(ArcRefusal::Unsettled),
        }
        kept.refusal().map_or(Ok(ArcHit::Off), Err)
    }
}

/// **A pieced arc a ray's crossings are counted on, piece by piece**:
/// a carrier with no closed-form ray intersection (a spline's).
pub(crate) trait PiecedCrossing<T: Decide>: PiecedArc<T> {
    /// How many times `ray` crosses the piece, where the piece settles
    /// it: `None` halves it.
    fn cross(&self, piece: &Self::Piece, ray: Ray<T>, band: Band) -> Option<usize>;

    /// **How many times the ray `q + d·t`, `t > 0`, crosses the arc**,
    /// counted in the loop's plane (`side` the in-plane unit normal to
    /// `d`), each piece settled by [`Self::cross`]. `None` where a piece
    /// meeting the ray settles neither its crossing nor its miss by the
    /// depth or the budget — a graze, or a crossing at a piece's end —
    /// which grazes the ray (why that is sound: the ray loop in
    /// [`super::containment`]'s walk). The walk calls it only for a
    /// point [`PiecedArc::contact`] read `Off`.
    fn crossings(&self, q: Point3<T>, d: Vec3<T>, side: Vec3<T>, band: Band) -> Option<usize> {
        let ray = Ray { q, d, side };
        let mut count = 0;
        let walk = bisect(self.roots(), |p| {
            if let Some(n) = self.cross(&p, ray, band) {
                count += n;
                return Step::Settled;
            }
            if Self::depth(&p) >= MAX_DEPTH {
                return Step::Stop(TooDeep);
            }
            Step::Halve(self.halves(p))
        });
        matches!(walk, Ok(None)).then_some(count)
    }
}

/// Where a point sits against a pieced arc — [`PiecedArc::contact`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ArcHit {
    /// Definitely off the arc.
    Off,
    /// Within the band of a point of the arc, clear of its ends, by the
    /// margin that decided it.
    On(OnEdgeAt),
    /// Within the band of one of the arc's two ends.
    End,
}

/// **How a boundary reading placed a point on a cell**: the margin that
/// decided it, and where on a spline edge. A spline has no closed-form
/// parameter of a point, so the reading that places one hands on the
/// parameter it placed it at, and a split there starts from it
/// (`boolean::reduce::split_other_at_point`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct OnEdgeAt {
    /// The margin that decided the point on the cell.
    pub(crate) margin: geom_core::MarginDiag,
    /// The parameter of a point of the edge within the band's zero of the
    /// placed one: a seed for its foot, and no foot itself. `None` on every
    /// carrier but a spline, and at a vertex.
    pub(crate) near: Option<f64>,
}

impl From<geom_core::MarginDiag> for OnEdgeAt {
    /// A placement on a cell that names no parameter.
    fn from(margin: geom_core::MarginDiag) -> Self {
        Self { margin, near: None }
    }
}

/// Why [`PiecedArc::contact`] places no point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ArcRefusal {
    /// A decision fell in the band's gap.
    Escalated(Indeterminate),
    /// A piece outlasted the reading's depth or budget before its ball
    /// came within the band.
    Unsettled,
}

impl From<Indeterminate> for ArcRefusal {
    fn from(diag: Indeterminate) -> Self {
        Self::Escalated(diag)
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::{Band, MarginDiag, Point3};

    use super::{ArcHit, ArcRefusal, ArcRows, PieceBall, PiecedArc};

    const ROWS: ArcRows<crate::containment::LoopRead> = crate::rows::ARC_LOOP_WALK.spline();

    fn band() -> Band {
        Band::new(1e-9, 1e-8).expect("a valid band")
    }

    fn at(x: f64) -> Point3<f64> {
        Point3::new(x, 0.0, 0.0)
    }

    /// An arc read as hand-placed leaves: each piece a ball of no
    /// reach, so every piece is a leaf and none is halved.
    struct StoodArc {
        ends: [Point3<f64>; 2],
        leaves: Vec<Point3<f64>>,
    }

    impl PiecedArc<f64> for StoodArc {
        type Piece = usize;
        fn ends(&self) -> [Point3<f64>; 2] {
            self.ends
        }
        fn roots(&self) -> Vec<usize> {
            (0..self.leaves.len()).collect()
        }
        fn depth(_: &usize) -> u32 {
            0
        }
        fn halves(&self, _: usize) -> [usize; 2] {
            panic!("every placed piece is a leaf")
        }
        fn ball(&self, piece: &usize) -> PieceBall<f64> {
            let c = self.leaves[*piece];
            PieceBall {
                center: c,
                reach: 0.0,
                on: c,
                at: None,
            }
        }
    }

    /// **The ends are the walk's premise** ([`PiecedArc::contact`]): the
    /// second end decided at the point answers past the first in band,
    /// since either end is `End`; but an end in band refuses ahead of a
    /// piece through the point, since `On` says the point is clear of
    /// both ends.
    #[test]
    fn an_end_in_band_blocks_the_walk_but_not_the_other_end() {
        let q = at(0.0);
        let end_at = StoodArc {
            ends: [at(5e-9), at(0.0)],
            leaves: vec![at(10.0)],
        };
        assert!(
            matches!(end_at.contact(q, ROWS, band()), Ok(ArcHit::End)),
            "the second end at the point answers past the first in band"
        );
        let piece_on = StoodArc {
            ends: [at(5e-9), at(10.0)],
            leaves: vec![at(0.0)],
        };
        assert!(
            matches!(
                piece_on.contact(q, ROWS, band()),
                Err(ArcRefusal::Escalated(_))
            ),
            "an end in band refuses ahead of a piece through the point"
        );
        let clear = StoodArc {
            ends: [at(10.0), at(20.0)],
            leaves: vec![at(0.0)],
        };
        assert!(
            matches!(clear.contact(q, ROWS, band()), Ok(ArcHit::On(_))),
            "with both ends decided clear, a piece through the point answers"
        );
    }

    /// **A poisoned leaf is a limit, ranked ahead of a leaf in band read
    /// before it** (the ladder's rule for a margin, `Kept::of`): the walk
    /// refuses with the poisoned reading.
    #[test]
    fn a_poisoned_leaf_outranks_an_earlier_leaf_in_band() {
        let arc = StoodArc {
            ends: [at(10.0), at(20.0)],
            leaves: vec![at(5e-9), at(f64::NAN)],
        };
        match arc.contact(at(0.0), ROWS, band()) {
            Err(ArcRefusal::Escalated(diag)) => assert_eq!(
                diag.margin,
                MarginDiag::INVALID,
                "the poisoned leaf's reading refuses, not the in-band one's"
            ),
            other => panic!("the leaves refuse in band, not {other:?}"),
        }
    }
}
