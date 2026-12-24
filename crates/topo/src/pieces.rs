//! **The result sort: every piece of material a solid of its own**
//! (`docs/DESIGN.md`, "A solid is one piece of material").
//!
//! A solid is one `Outer` shell and the `Void` shells of the cavities in
//! its material. A verb that builds its result under one solid (the
//! boolean's combine door grafts every kept shell under operand A's
//! solid) hands that solid here, and each `Outer` leaves with the voids
//! its material surrounds.
//!
//! # The reading
//!
//! Each shell's role is the side at infinity of its faces
//! ([`shell_role`] through [`ShellRead`], the reader check 10 uses). A
//! solid with one shell, or with at most one decided `Outer`, is left as
//! it is and nothing is probed. A shell whose role stays undecided there
//! moves nothing: beside at most one decided `Outer` it cannot make a
//! second piece, and check 10 refuses it at the at-rest gate the
//! caller runs next, where its scalar runs one (`ShellRoleUndecided`).
//! A role refused because the base refused the body's copy (a dual's)
//! refuses the sort wherever it stands ([`PieceSortError::RoleUnread`]):
//! no gate at a dual reads a role.
//!
//! What a role is at each scalar the sort admits:
//!
//! - `f64` and the probe: the side its aimed rays read, or else the
//!   sign of its volume certified through the scalar's own lane.
//! - `Interval`: the same side, each decision certified over the
//!   enclosures the body's intervals hold.
//! - `Sym` over a certifying base: the base's reading run at `Sym`
//!   itself, a margin identically zero deciding as zero.
//! - A dual over `f64` or over `Interval`: the side its rays read on the
//!   value channel, and where none reads, the sign of its volume read at
//!   its base on the body copied out
//!   ([`AtRestPolicy::roles_at_base`](crate::props::AtRestPolicy::roles_at_base)):
//!   the base's role, or its refusal of the walk or of the copy; it states
//!   nothing about the tangent.
//!
//! In a solid with two or more decided `Outer`s, every shell is read
//! where it stands ([`witness_insides`], the crate's witness ladder,
//! which check 10 reads too).
//! The shells whose closed surface a shell lies inside nest, so the
//! innermost of them is the one inside all the others:
//!
//! - a `Void`'s innermost encloser is its owner, and must be an `Outer`;
//! - an `Outer`'s innermost encloser, if any, must be a `Void`: an
//!   island stands in a cavity. An `Outer` straight inside another
//!   `Outer` of the same piece of material is overlapping material, which
//!   no piece is bounded by.
//!
//! An encloser's own enclosers are read only when a shell has more than
//! one, so a shell nothing asks about is probed once. Two shells that
//! cannot nest are never probed against each other (`Screen`), which a
//! caller states two ways. The boolean hands over its sweep's certified
//! face boxes: two shells whose boxes are apart cannot nest, so its
//! pieces side by side cost no probe and record no decision. The split
//! of an operand of two or more solids hands the operand solid each
//! shell descends from ([`Descent`]): those solids are separate pieces,
//! overlapping or not, and a shell of one is never a cavity's island or
//! an overlap of another's (DESIGN `[operations.operators]`, a one-input
//! operation over an assembly acts on its pieces). With neither, every
//! pair of shells is probed.
//! A probe reads a ray that crosses nothing off
//! the shell's role, already decided ([`ShellRead`]), rather than off a
//! closed-form volume a curved face may not certify.
//!
//! # Refusals
//!
//! Where ownership cannot be read the sort refuses ([`PieceSortError`])
//! naming the shell, and no shell of the body moves: every solid's
//! pieces are read before the first move.
//!
//! # The move
//!
//! The first `Outer` of the solid, in its own order, keeps the solid;
//! every other `Outer` moves into a new solid
//! ([`Body::move_shells_to_new_solid`](crate::construction::Construct::move_shells_to_new_solid)) with its voids, outer shell
//! first. Ownership moves and nothing else: every face, edge and vertex
//! keeps its key, so contact and lineage records keyed by them stand.
//!
//! [`shell_role`]: crate::props::shell_role

use geom_core::{Band, Decide, Tol};

use crate::body::Body;
use crate::entity::{FaceKey, ShellKey, SolidKey};
use crate::props::{ShellClassifyError, ShellRole};
use crate::solid_contain::PointInSolidError;
use crate::stands::{Insides, ShellRead, witness_insides};

/// Why the sort could not read which piece a shell belongs to
/// (closed enum, D4 ¶3). Every arm refuses before any shell of the body
/// moves.
#[derive(Clone, Debug)]
pub enum PieceSortError {
    /// The shell's role (`Outer` or `Void`) is not decided in a solid
    /// with two decided `Outer` shells, so which piece it belongs to
    /// matters and is unknown. The role read's refusal rides whole: it
    /// is the shell-role decision's, with that decision's one ending,
    /// as check 10 reports the same shell.
    RoleUnread {
        /// The shell.
        shell: ShellKey,
        /// The role read's refusal.
        source: ShellClassifyError,
    },
    /// Every witness of the shell ([`crate::stands`]: its vertices,
    /// edge midpoints and planar face interiors) lies on another shell,
    /// so none says where it stands.
    WitnessTouching {
        /// The shell.
        shell: ShellKey,
    },
    /// The point-in-solid walk refused at a witness of the shell other
    /// than in band, or no witness decided and one read in band (its
    /// reading). A difference keeping a torus face a spline chord trims
    /// reaches it (`PartialTorusFace`;
    /// `work/inside/point-in-solid-refuses-a-torus-face-bounded-by-a-spline-chord.md`).
    Probe {
        /// The shell.
        shell: ShellKey,
        /// The walk's refusal.
        source: PointInSolidError,
    },
    /// Two shells around this one stand at one depth, so they do not
    /// nest: shells that cross, which no piece is bounded by.
    Crossing {
        /// The shell whose surroundings do not nest.
        shell: ShellKey,
    },
    /// No piece's material surrounds this `Void`: nothing encloses it,
    /// or the innermost shell around it is another `Void`.
    NoOwner {
        /// The cavity.
        shell: ShellKey,
    },
    /// This `Outer` stands straight inside another `Outer`, with no
    /// cavity between: overlapping material, which no piece is bounded
    /// by.
    Overlapping {
        /// The inner `Outer`.
        shell: ShellKey,
    },
    /// A shell of a split's side whose faces descend from `solids`
    /// operand solids, not one ([`Descent`]): two, a shell joining two
    /// pieces of the assembly the split acts on piece by piece; none, a
    /// shell the split's lineage does not state.
    Descent {
        /// The shell.
        shell: ShellKey,
        /// How many operand solids its faces descend from.
        solids: usize,
    },
    /// The move refused (a desync: every precondition it checks holds
    /// by construction here).
    Move(crate::euler::EulerOpError),
}

// The shell rides in `Debug`; the message names it in words. The sort
// can read an operand as well as a result (a split whose plane misses
// its operand sorts the operand), so a shape no verb builds may have
// been read from a file.
// Every arm is one sentence and then its one ending; an arm that
// carries a refusal ends in that refusal's.
impl PieceSortError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        use geom_brep::recourse::read_at;
        let (what, ending) = match self {
            Self::RoleUnread { source, .. } => {
                return write!(
                    f,
                    "whether a shell of the body bounds material or a cavity could not be \
                     decided, so the piece it belongs to is unknown: {}",
                    read_at(source, at)
                );
            }
            Self::WitnessTouching { .. } => (
                "every point of a shell of the body that could say where it stands lies on \
                 another shell, so the piece it belongs to could not be read"
                    .to_owned(),
                geom_core::NOT_YET_ENDING,
            ),
            Self::Probe { source, .. } => {
                return write!(
                    f,
                    "the piece a shell of the body belongs to could not be read: {}",
                    read_at(source, at)
                );
            }
            Self::Crossing { .. } => (
                "two shells of the body cross, and no piece of material is bounded by \
                 crossing shells"
                    .to_owned(),
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            Self::NoOwner { .. } => (
                "no piece of material surrounds a cavity of the body".to_owned(),
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            Self::Overlapping { .. } => (
                "a shell of the body stands inside another piece's material with no cavity \
                 between, so their material overlaps"
                    .to_owned(),
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            Self::Descent { solids: 0, .. } => (
                "a shell of a side of the split descends from no solid of the operand".to_owned(),
                geom_core::KERNEL_DEFECT_ENDING,
            ),
            Self::Descent { .. } => (
                "a shell of a side of the split joins material of two of the operand's solids, \
                 which the split keeps apart as separate pieces"
                    .to_owned(),
                geom_core::NOT_YET_ENDING,
            ),
            Self::Move(e) => (
                format!(
                    "moving a piece into its own solid failed: {}",
                    read_at(e, at)
                ),
                geom_core::KERNEL_DEFECT_ENDING,
            ),
        };
        write!(f, "{what}. {ending}")
    }
}

geom_brep::ended_by_write!(PieceSortError);

impl std::error::Error for PieceSortError {}

/// Sorts every solid of `body` into pieces (module docs). `quad` is the
/// lane the shells' roles are read through, as check 10 reads them.
/// `face_box`, when given, is a certified padded box of a face: two
/// shells whose faces' boxes hull apart are never probed against each
/// other ([`Screen`]). The boolean passes its sweep's boxes; a caller
/// without them passes `None` and every pair is probed. `descent`, when
/// given, names the operand solid each shell descends from, and two
/// shells of different operand solids are never probed against each
/// other.
///
/// # Errors
///
/// [`PieceSortError`], before any shell of the body moves.
pub(crate) fn sort_into_pieces<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    band: Band,
    tol: Tol,
    quad: Option<T::QuadLane>,
    // cover-reader: prunes — the screen's face boxes for each shell: a bigger box costs a point-in-solid probe, never an answer
    face_box: Option<FaceBox<'_, T>>,
    descent: Option<Descent<'_>>,
) -> Result<(), PieceSortError> {
    let solids: Vec<SolidKey> = body.solids().map(|(k, _)| k).collect();
    let mut moves = Vec::new();
    for solid in solids {
        // cover-reader: prunes — the screen's face boxes for each shell: a bigger box costs a point-in-solid probe, never an answer
        moves.extend(pieces_of(body, solid, band, tol, quad, face_box, descent)?);
    }
    for piece in moves {
        body.move_shells_to_new_solid(&piece)
            .map_err(|e| PieceSortError::Move(e.from_driver()))?;
    }
    Ok(())
}

/// The pieces of `solid` that leave it, each as the shell list its new
/// solid takes (outer shell first, then its voids in the solid's order).
fn pieces_of<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    solid: SolidKey,
    band: Band,
    tol: Tol,
    quad: Option<T::QuadLane>,
    // cover-reader: prunes — the boolean's exit builds the face-box closure the screen reads: a bigger box costs a probe, never an answer
    face_box: Option<FaceBox<'_, T>>,
    descent: Option<Descent<'_>>,
) -> Result<Vec<Vec<ShellKey>>, PieceSortError> {
    let Some(shells) = body.shells_of_solid(solid) else {
        return Ok(Vec::new());
    };
    if shells.len() < 2 {
        return Ok(Vec::new());
    }
    let read: Vec<Result<ShellRead<'_, T>, PieceSortError>> = shells
        .iter()
        .map(|&shell| {
            ShellRead::of(body, shell, band, tol, quad)
                .map_err(|source| PieceSortError::RoleUnread { shell, source })
        })
        .collect();
    let decided_outers = read
        .iter()
        .flatten()
        .filter(|r| r.role == ShellRole::Outer)
        .count();
    // A role refused for want of the body's copy at the base refuses here,
    // wherever it stands: no gate at this scalar reads a role.
    if let Some(Err(refused)) = read.iter().find(|r| {
        matches!(r, Err(PieceSortError::RoleUnread { source, .. }) if source.base_uncopied().is_some())
    }) {
        return Err(refused.clone());
    }
    // At most one decided `Outer`: nothing moves, and a role left unread
    // here is refused by check 10 at the at-rest gate the caller runs
    // next, where its scalar runs one (`ShellRoleUndecided`).
    if decided_outers < 2 {
        return Ok(Vec::new());
    }
    let reads = read.into_iter().collect::<Result<Vec<_>, _>>()?;

    // cover-reader: prunes — the boolean's exit builds the face-box closure the screen reads: a bigger box costs a probe, never an answer
    let screen = Screen::of(body, &reads, face_box, descent);
    let mut enclosers: Vec<Option<Vec<usize>>> = vec![None; reads.len()];
    let mut owner: Vec<Option<usize>> = vec![None; reads.len()];
    for i in 0..reads.len() {
        let shell = reads[i].shell;
        let inner = innermost(body, i, &reads, &screen, &mut enclosers, band, tol)?;
        match (reads[i].role, inner.map(|t| reads[t].role)) {
            (ShellRole::Void, Some(ShellRole::Outer)) => owner[i] = inner,
            (ShellRole::Void, _) => return Err(PieceSortError::NoOwner { shell }),
            (ShellRole::Outer, Some(ShellRole::Outer)) => {
                return Err(PieceSortError::Overlapping { shell });
            }
            (ShellRole::Outer, _) => {}
        }
    }

    Ok((0..reads.len())
        .filter(|&i| reads[i].role == ShellRole::Outer)
        .skip(1)
        .map(|o| {
            core::iter::once(reads[o].shell)
                .chain(
                    (0..reads.len())
                        .filter(|&v| owner[v] == Some(o))
                        .map(|v| reads[v].shell),
                )
                .collect()
        })
        .collect())
}

/// The innermost of the shells `reads[i]` lies inside, or `None` when it
/// lies inside none. The enclosers of a shell nest, so the innermost has
/// exactly `around.len() - 1` of them among `around`, and each depth
/// occurs once; two at one depth are shells that cross.
fn innermost<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    i: usize,
    reads: &[ShellRead<'_, T>],
    screen: &Screen,
    memo: &mut [Option<Vec<usize>>],
    band: Band,
    tol: Tol,
) -> Result<Option<usize>, PieceSortError> {
    let around = read_enclosers(body, i, reads, screen, memo, band, tol)?;
    match around[..] {
        [] => Ok(None),
        [only] => Ok(Some(only)),
        _ => {
            let mut depths = Vec::with_capacity(around.len());
            for &t in &around {
                let theirs = read_enclosers(body, t, reads, screen, memo, band, tol)?;
                depths.push((theirs.iter().filter(|u| around.contains(u)).count(), t));
            }
            depths.sort_unstable();
            if depths.iter().enumerate().any(|(d, &(depth, _))| depth != d) {
                return Err(PieceSortError::Crossing {
                    shell: reads[i].shell,
                });
            }
            Ok(depths.last().map(|&(_, t)| t))
        }
    }
}

/// The shells whose closed surface `reads[i]` lies inside, memoised in
/// `memo`.
fn read_enclosers<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    i: usize,
    reads: &[ShellRead<'_, T>],
    screen: &Screen,
    memo: &mut [Option<Vec<usize>>],
    band: Band,
    tol: Tol,
) -> Result<Vec<usize>, PieceSortError> {
    if let Some(known) = &memo[i] {
        return Ok(known.clone());
    }
    let shell = reads[i].shell;
    let around: Vec<usize> =
        match witness_insides(body, i, reads, &|t| screen.may_meet(i, t), band, tol) {
            Insides::Read(inside) => (0..reads.len()).filter(|&t| inside[t]).collect(),
            Insides::Touching => return Err(PieceSortError::WitnessTouching { shell }),
            Insides::Refused(source) => return Err(PieceSortError::Probe { shell, source }),
        };
    memo[i] = Some(around.clone());
    Ok(around)
}

/// A certified padded box of a face, `None` where it does not build:
/// the boolean's sweep boxes ([`crate::boxes::face_box`]).
pub(crate) type FaceBox<'a, T> = &'a dyn Fn(&Body<T>, FaceKey) -> Option<bvh::Aabb>;

/// The operand solid a shell of the sorted body descends from, named
/// for every shell.
pub(crate) type Descent<'a> = &'a dyn Fn(ShellKey) -> SolidKey;

/// Whether two shells, loops or faces named `a` and `b` lie in two
/// different operand solids: both named, and not the same.
pub(crate) fn apart(a: Option<SolidKey>, b: Option<SolidKey>) -> bool {
    matches!((a, b), (Some(a), Some(b)) if a != b)
}

/// Each shell's box — the hull of its faces' [`FaceBox`]es — so two
/// shells whose boxes are certified apart are never probed against each
/// other: one cannot lie inside the other. A shell whose box does not
/// build, or every shell when no `FaceBox` is given, is screened out of
/// nothing by its box. Each shell's [`Descent`] too, when given: two
/// shells descending from different operand solids are separate pieces
/// and are never probed against each other.
struct Screen {
    boxes: Vec<Option<bvh::Aabb>>,
    descent: Vec<Option<SolidKey>>,
}

impl Screen {
    fn of<T: Decide>(
        body: &Body<T>,
        reads: &[ShellRead<'_, T>],
        // cover-reader: prunes — the piece sort's screen over the result's face boxes: two shells whose boxes clear are never probed against each other; a bigger box costs a probe
        face_box: Option<FaceBox<'_, T>>,
        descent: Option<Descent<'_>>,
    ) -> Self {
        let boxes = reads
            .iter()
            .map(|r| {
                // cover-reader: prunes — the piece sort's screen over the result's face boxes: two shells whose boxes clear are never probed against each other; a bigger box costs a probe
                let face_box = face_box?;
                r.sel
                    .faces()
                    .iter()
                    .try_fold(None, |hull: Option<bvh::Aabb>, &f| {
                        // cover-reader: prunes — the piece sort's screen over the result's face boxes: two shells whose boxes clear are never probed against each other; a bigger box costs a probe
                        let b = face_box(body, f)?;
                        Some(Some(hull.map_or(b, |h| h.hull(&b))))
                    })?
            })
            .collect();
        let descent = reads
            .iter()
            .map(|r| descent.map(|of| of(r.shell)))
            .collect();
        Self { boxes, descent }
    }

    fn may_meet(&self, i: usize, t: usize) -> bool {
        let boxes_apart = match (&self.boxes[i], &self.boxes[t]) {
            (Some(a), Some(b)) => !a.overlaps(b),
            _ => false,
        };
        !boxes_apart && !apart(self.descent[i], self.descent[t])
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::{Band, Tol};

    use super::{PieceSortError, sort_into_pieces};
    use crate::body::Body;
    use crate::test_support_fixtures::brick;

    type Range = (f64, f64);

    /// Every `(box, inside_out)` filed under one solid: an outward box is
    /// an `Outer` shell, an inside-out one a `Void`.
    fn one_solid(boxes: &[([Range; 3], bool)]) -> Body<f64> {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        for &([x, y, z], inside_out) in boxes {
            let b = brick(x, y, z, tol);
            let b = if inside_out { b.revert().unwrap() } else { b };
            crate::graft_disjoint_all_keyed(&mut body, &b).unwrap();
        }
        body.merge_all_solids().unwrap();
        body
    }

    fn sort(body: &mut Body<f64>) -> Result<(), PieceSortError> {
        sort_at(body)
    }

    fn sort_at<T: geom_core::Decide + crate::props::AtRestPolicy>(
        body: &mut Body<T>,
    ) -> Result<(), PieceSortError> {
        let tol = Tol::witness();
        sort_into_pieces(body, Band::linear(tol).unwrap(), tol, None, None, None)
    }

    /// **A cavity no piece surrounds refuses**: two side-by-side cubes
    /// and an inside-out cube outside both.
    #[test]
    fn a_void_outside_every_outer_has_no_owner() {
        let mut body = one_solid(&[
            ([(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)], false),
            ([(3.0, 4.0), (0.0, 1.0), (0.0, 1.0)], false),
            ([(6.0, 7.0), (0.0, 1.0), (0.0, 1.0)], true),
        ]);
        let cavity = body.shells().nth(2).unwrap().0;
        assert!(
            matches!(sort(&mut body), Err(PieceSortError::NoOwner { shell }) if shell == cavity)
        );
        assert_eq!(body.solids().count(), 1, "nothing moved");
    }

    /// **Shells that cross refuse rather than guess**: a cube and a bar
    /// through it, neither's corners inside the other, and a cavity
    /// inside both — two shells around it at one depth.
    #[test]
    fn a_void_inside_two_crossing_outers_refuses_as_crossing() {
        let mut body = one_solid(&[
            ([(0.0, 2.0), (0.0, 2.0), (0.0, 2.0)], false),
            ([(0.5, 1.5), (-1.0, 3.0), (0.5, 1.5)], false),
            ([(0.8, 1.2), (0.8, 1.2), (0.8, 1.2)], true),
        ]);
        let cavity = body.shells().nth(2).unwrap().0;
        assert!(
            matches!(sort(&mut body), Err(PieceSortError::Crossing { shell }) if shell == cavity)
        );
        assert_eq!(body.solids().count(), 1, "nothing moved");
    }

    /// **Side by side**: three cubes and no cavity split one solid per
    /// cube, the first keeping the original solid.
    #[test]
    fn outers_alone_split_one_solid_each() {
        let mut body = one_solid(&[
            ([(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)], false),
            ([(3.0, 4.0), (0.0, 1.0), (0.0, 1.0)], false),
            ([(6.0, 7.0), (0.0, 1.0), (0.0, 1.0)], false),
        ]);
        let keeper = body.solids().next().unwrap().0;
        let order: Vec<_> = body.shells().map(|(k, _)| k).collect();
        sort(&mut body).unwrap();
        assert_eq!(body.shells_of_solid(keeper).unwrap(), &order[..1]);
        let mut filed: Vec<_> = body.solids().map(|(_, s)| s.shells.clone()).collect();
        filed.sort();
        assert_eq!(filed, order.iter().map(|&s| vec![s]).collect::<Vec<_>>());
    }

    /// **An `Outer` straight inside an `Outer` is overlapping material**:
    /// two pieces' worth of shells, one inside the other with no cavity
    /// between, refuse rather than split into two solids that overlap.
    #[test]
    fn an_outer_inside_an_outer_refuses_as_overlapping() {
        let mut body = one_solid(&[
            ([(0.0, 6.0), (0.0, 6.0), (0.0, 6.0)], false),
            ([(2.0, 4.0), (2.0, 4.0), (2.0, 4.0)], false),
        ]);
        let inner = body.shells().nth(1).unwrap().0;
        assert!(matches!(
            sort(&mut body),
            Err(PieceSortError::Overlapping { shell }) if shell == inner
        ));
        assert_eq!(body.solids().count(), 1, "nothing moved");
    }

    /// **Shells of different operand solids are never probed against
    /// each other**: a hollow cube, a cube buried in its wall and a cube
    /// in its cavity, each named its own operand solid by the descent
    /// (the hollow cube's cavity its own), sort into three pieces, the
    /// cavity kept with its owner; with no descent the buried cube is
    /// overlapping material.
    #[test]
    fn a_descent_keeps_each_operand_solids_shells_its_own_piece() {
        let shells = [
            ([(0.0, 6.0), (0.0, 6.0), (0.0, 6.0)], false),
            ([(1.0, 5.0), (1.0, 5.0), (1.0, 5.0)], true),
            ([(0.2, 0.8), (0.2, 0.8), (0.2, 0.8)], false),
            ([(2.0, 4.0), (2.0, 4.0), (2.0, 4.0)], false),
        ];
        let mut body = one_solid(&shells);
        let order: Vec<_> = body.shells().map(|(k, _)| k).collect();
        let mut named = slotmap::SlotMap::<crate::entity::SolidKey, ()>::with_key();
        let piece = [named.insert(()), named.insert(()), named.insert(())];
        let of = [piece[0], piece[0], piece[1], piece[2]];
        let descent = |shell| of[order.iter().position(|&s| s == shell).unwrap()];
        let mut plain = body.clone();
        assert!(matches!(
            sort(&mut plain),
            Err(PieceSortError::Overlapping { shell }) if shell == order[2]
        ));
        let tol = Tol::witness();
        sort_into_pieces(
            &mut body,
            Band::linear(tol).unwrap(),
            tol,
            None,
            None,
            Some(&descent),
        )
        .unwrap();
        let mut filed: Vec<_> = body.solids().map(|(_, s)| s.shells.clone()).collect();
        filed.sort();
        let mut want = vec![order[..2].to_vec(), vec![order[2]], vec![order[3]]];
        want.sort();
        assert_eq!(filed, want, "three pieces, the cavity with its owner");
    }

    /// **A thin sheet reads its role off its pair**: beside two cubes, a
    /// sheet `(1 + K)·ε` thick, whose signed volume stays in band but whose
    /// two faces are a definite pair, is a third piece of material.
    #[test]
    fn a_thin_sheet_beside_two_pieces_is_a_third() {
        let tol = Tol::witness();
        let t = (1.0 + tol.k()) * tol.eps();
        let mut body = one_solid(&[
            ([(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)], false),
            ([(3.0, 4.0), (0.0, 1.0), (0.0, 1.0)], false),
            ([(6.0, 7.0), (0.0, 1.0), (0.0, t)], false),
        ]);
        let sheet = body.shells().nth(2).unwrap().0;
        sort(&mut body).expect("every role reads");
        assert_eq!(body.solids().count(), 3, "three pieces");
        assert_eq!(
            filed_with(&body, sheet),
            [sheet],
            "the sheet is a solid of its own"
        );
    }

    /// The two cubes of the rows below beside a third whose every plane's
    /// origin is NaN, at a dual: no aimed ray reads it, and the dual reads
    /// its volume's sign at its base on the body copied out, which the
    /// base refuses (an edge on a NaN plane does not certify; a certifying
    /// scalar reads the sign off the cube's corners, which hold no NaN);
    /// `two` keeps both cubes, else only the first.
    fn beside_a_poisoned_cube(two: bool) -> Body<geom_core::Dual64> {
        use geom_core::Real as _;
        let tol = Tol::witness();
        let cubes: &[[Range; 3]] = if two {
            &[
                [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)],
                [(3.0, 4.0), (0.0, 1.0), (0.0, 1.0)],
            ]
        } else {
            &[[(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)]]
        };
        let mut body = Body::<geom_core::Dual64>::new();
        for &[x, y, z] in cubes {
            crate::graft_disjoint_all_keyed(&mut body, &brick(x, y, z, tol)).unwrap();
        }
        let nan = geom_core::Dual64::from_f64(f64::NAN);
        let mut poisoned = brick::<geom_core::Dual64>((6.0, 7.0), (0.0, 1.0), (0.0, 1.0), tol);
        for surface in poisoned.surfaces.values_mut() {
            if let Some(geom::Surface::Plane { frame, .. }) = surface.plain_mut_for_tests() {
                *frame = frame.with_origin(geom_core::Point3::new(nan, nan, nan));
            }
        }
        crate::graft_disjoint_all_keyed(&mut body, &poisoned).unwrap();
        body.merge_all_solids().unwrap();
        body
    }

    /// **A role read over a poisoned body is the kernel's or the file's,
    /// never a loosening**: beside two cubes, a third whose every plane's
    /// origin is NaN. At a dual its sign is read at the base on the body
    /// copied out, and the base refuses the copy on an edge of a NaN
    /// plane: a NaN is no rounding a measurement limit covers, so no
    /// tolerance is offered and the ending is the kernel's or the file's.
    #[test]
    fn a_poisoned_role_beside_two_pieces_offers_no_tolerance() {
        let mut body = beside_a_poisoned_cube(true);
        let third = body.shells().nth(2).unwrap().0;
        let err = sort_at(&mut body).expect_err("the third shell's margin is poisoned");
        assert!(
            matches!(err, PieceSortError::RoleUnread { shell, .. } if shell == third),
            "{err:?}"
        );
        let text = err.render(geom_brep::recourse::Reading::Build);
        let head = "whether a shell of the body bounds material or a cavity could not be decided, \
                    so the piece it belongs to is unknown: a dual reads a volume's sign at its \
                    base scalar, on the body copied out, and the base refused the copy: an edge: \
                    the residual against one of the edge's surfaces at sample 0 escalated: margin \
                    is invalid (NaN or a refused enclosure) against the ambiguity band";
        assert!(text.starts_with(head), "{text}");
        assert!(
            text.ends_with(geom_core::KERNEL_OR_FILE_DEFECT_ENDING),
            "the kernel's or the file's: {text}"
        );
        assert!(!text.contains("tolerance"), "no tolerance offered: {text}");
        assert_eq!(body.solids().count(), 1, "nothing moved");
    }

    /// **An undecided shell beside one decided `Outer` stays under its
    /// solid** (the residue the sort leaves by design): at `f64`, a cube
    /// whose surfaces are all pending, beside one cube, is a second piece
    /// no reader can name, and the sort moves nothing; check 10 refuses it
    /// at the at-rest gate. At a dual the same place refuses: its role is
    /// refused for want of the body's copy at the base, which no gate at a
    /// dual reads (the poisoned cube's copy refuses on its NaN planes).
    #[test]
    fn an_unread_shell_beside_one_piece_stays_under_its_solid() {
        let tol = Tol::witness();
        let mut body = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let mut pending = brick::<f64>((6.0, 7.0), (0.0, 1.0), (0.0, 1.0), tol);
        for surface in pending.surfaces.values_mut() {
            *surface = crate::SurfaceSlot::pending();
        }
        crate::graft_disjoint_all_keyed(&mut body, &pending).unwrap();
        body.merge_all_solids().unwrap();
        let before: Vec<_> = body.shells().map(|(k, _)| k).collect();
        sort_at(&mut body).expect("silent beside one decided Outer");
        assert_eq!(filed_with(&body, before[1]), before, "nothing moved");
        let mut dual = beside_a_poisoned_cube(false);
        let poisoned = dual.shells().nth(1).unwrap().0;
        match sort_at(&mut dual) {
            Err(PieceSortError::RoleUnread { shell, source })
                if shell == poisoned && source.base_uncopied().is_some() => {}
            other => panic!("the dual refuses on the copy: {other:?}"),
        }
        assert_eq!(dual.solids().count(), 1, "nothing moved at the dual");
    }

    /// The solid holding `shell` after the sort, and its shells.
    fn filed_with(
        body: &Body<impl geom_core::Decide>,
        shell: crate::entity::ShellKey,
    ) -> Vec<crate::entity::ShellKey> {
        body.solids()
            .map(|(_, s)| s.shells.clone())
            .find(|shells| shells.contains(&shell))
            .expect("every shell is filed")
    }

    /// **A cavity every corner of which touches its owner is read at an
    /// edge midpoint**: a square tunnel-shaped cavity spanning the
    /// slab's full thickness, so its eight corners lie on the slab's top
    /// and bottom faces, and the midpoint of each upright edge is inside
    /// the slab's material. Beside it, a second cube to sort.
    #[test]
    fn a_cavity_touching_at_every_corner_is_read_at_an_edge_midpoint() {
        let mut body = one_solid(&[
            ([(0.0, 3.0), (0.0, 3.0), (0.0, 1.0)], false),
            ([(5.0, 6.0), (0.0, 1.0), (0.0, 1.0)], false),
            ([(1.0, 2.0), (1.0, 2.0), (0.0, 1.0)], true),
        ]);
        let order: Vec<_> = body.shells().map(|(k, _)| k).collect();
        sort(&mut body).expect("the cavity is read past its corners");
        assert_eq!(filed_with(&body, order[2]), vec![order[0], order[2]]);
        assert_eq!(filed_with(&body, order[1]), vec![order[1]]);
    }

    /// **A cavity every corner and edge of which touches its owner is
    /// read at a face interior**: the lower half of a cube, carved out
    /// of it, so five of its faces lie on the cube's and its top face's
    /// interior is inside the cube's material.
    #[test]
    fn a_cavity_touching_at_every_edge_is_read_at_a_face_interior() {
        let mut body = one_solid(&[
            ([(0.0, 2.0), (0.0, 2.0), (0.0, 2.0)], false),
            ([(5.0, 6.0), (0.0, 1.0), (0.0, 1.0)], false),
            ([(0.0, 2.0), (0.0, 2.0), (0.0, 1.0)], true),
        ]);
        let order: Vec<_> = body.shells().map(|(k, _)| k).collect();
        sort(&mut body).expect("the cavity is read at its top face");
        assert_eq!(filed_with(&body, order[2]), vec![order[0], order[2]]);
        assert_eq!(filed_with(&body, order[1]), vec![order[1]]);
    }

    /// **A shell every witness of which lies on another refuses**: a
    /// cavity the very shape of the cube it is filed with, so each
    /// corner, edge midpoint and face interior of either lies on the
    /// other.
    #[test]
    fn a_shell_lying_wholly_on_another_refuses_witness_touching() {
        let mut body = one_solid(&[
            ([(0.0, 2.0), (0.0, 2.0), (0.0, 2.0)], false),
            ([(5.0, 6.0), (0.0, 1.0), (0.0, 1.0)], false),
            ([(0.0, 2.0), (0.0, 2.0), (0.0, 2.0)], true),
        ]);
        let cube = body.shells().next().unwrap().0;
        assert!(matches!(
            sort(&mut body),
            Err(PieceSortError::WitnessTouching { shell }) if shell == cube
        ));
        assert_eq!(body.solids().count(), 1, "nothing moved");
    }
}
