//! **Values** (FORK-S3M; D10 `[placement.values]`): one freedom a
//! bundle's mates leave, set to a number.
//!
//! A value names no mate. Where a mate fixes one direction and leaves the
//! turn about it (a plane, an axis, a pivot or a direction mate), its chart
//! ([`Chart`]) is read once from that mate's two poses and its
//! orientation `O`: the mated direction `d` (the target's, reversed
//! where the mate's sense is opposed), the copy's mated direction `d_c` in its own
//! coordinates, and the **least turn** `S` carrying `n = O·d_c` onto
//! `d`. The copy's turn is `rot(a, θ)·S·O`, where `θ`, the one spin, is
//! the angle about the target's own direction `a` (its outward normal
//! for a plane: the target's direction with every flip along its
//! definition undone, carried or not, [`flipped`]), whatever the
//! contact's sense, left after the least turn. So no reference axis is
//! chosen on either side, and a rest turns its spin the same way
//! whatever its sense. A
//! slide runs along a direction it names ([`Chart::slide_direction`]):
//! the mated direction, a target axis as `S` carries it, or a direction
//! read off a body in the target space. Each is a function of the
//! copy's relative pose alone, so no order of the values is chosen, and
//! nothing about the body the target pose is read off enters the chart.
//!
//! The least turn has no answer at its one pole, `n = −d`, the
//! orientation written backwards; inside the band about it the chart
//! refuses ([`super::MateFault::Backwards`]), naming the orientation to
//! write. Short of the pole `S` is smooth in `d`, so a tilt of the
//! target by a sliver moves a copy by a sliver; its rounding grows as
//! `2u/|n + d|` toward the pole, which the band's conditioning edge
//! holds within ε at `f64`.
//!
//! [`settle`] places a folded bundle's copy at its values: the spin
//! turns the copy about `a` inside the bundle's residual, then the copy
//! stands where the mate seats it — the point of what it leaves nearest
//! the target's origin — plus the sum of its slides, each its value
//! along its direction in what the mate leaves. A carried axis lies
//! there where `n` is a target axis or the mate leaves every
//! translation; otherwise it runs along its part there, and the written
//! slides are admitted only where those parts span what the mate
//! leaves, decided once from the source's geometry by the one verdict
//! [`read_back`] reads them by too ([`Chart::span`],
//! [`super::NoChartWhy::SlidesDoNotSpan`]). A slide along a read
//! direction runs along its part in what the mate leaves, and is
//! admitted where its stand-off, the length its value would leave the
//! copy off what the mate leaves (a length, so levered over no arm), is
//! within the band and the slides stay independent over the session
//! box, decided at evaluation at the placement
//! ([`super::NoChartWhy::ReadSlidesDoNotSpan`]). On axes that lie in
//! what the mate leaves the sum is the copy's origin measured along
//! them. The values are taken in one order whatever order they are
//! listed in, so the listed order moves no bit. Where no direction is
//! fixed, the spins are a chain the author orders ([`chain`]): about
//! the copy's origin or a read line with no mate ([`unmated_motion`]),
//! about the mated point beside a lone point mate.
//!
//! A pivot mate leaves the chart's spin alone. A flag mate fixes every
//! turn, so it has no chart: its one slide is the copy's origin measured
//! from the target's along the target's own line, which runs with the
//! face on its left ([`crate::pose::FlagLine`]), every flip along the
//! target's definition undone.

use super::MateRead;
use geom_core::linalg::{Affine3, Mat3, Point3, UnitVec3, Vec3};
use geom_core::predicate::{Band, Margin, Sign};
use geom_core::{Angle, RigidMotion};

use super::coset::{Arm, Coset, Subgroup, after_turn};
use super::reach::Reached;
use super::solve::SolveScalar;
use super::{Coord, MateFault, MateRef, NoChartWhy, Orientation, TargetAxis};
use crate::NodeErrorKind;
use crate::pose::PoseValue;

/// **The chart of the one mate fixing a direction, in the target
/// space.**
#[derive(Debug, Clone, Copy)]
pub(crate) struct Chart<T: geom_core::Real> {
    /// The mated direction: the target's, reversed where the mate's
    /// sense is opposed.
    d: UnitVec3<T>,
    /// **The direction the one spin turns about**: the target's own,
    /// `d` with the mate's sense and every flip along the target's pose
    /// undone, so the spin's sense is the target's whatever the
    /// contact's.
    about: UnitVec3<T>,
    /// The least turn `S`, minted as the turn it is: its axes are the
    /// target axes as it carries them, `S·x`, `S·y`, `S·z`
    /// ([`Self::carried`]).
    turn: RigidMotion<T>,
    /// Where the orientation puts the copy's mated direction, `O·d_c`.
    n: Vec3<T>,
    /// The target axis `n` is exactly, where it is one.
    aligned: Option<usize>,
    /// The orientation.
    orient: Orientation,
    /// A unit direction across `n`, in the orientation's coordinates:
    /// `S·u` on the target's side and `O⁻¹·u` on the copy's are the two
    /// directions the spin is measured between.
    across: Vec3<T>,
    /// Where the mate seats the copy, read off its two values' own
    /// invariants ([`Seat`]).
    seat: Seat<T>,
    /// The band.
    band: Band,
}

/// **What a mate's two values fix of the copy's translation**, in
/// closed form: `t` the translation of a placed map whose linear part
/// `R` carries the copy's mated direction onto `d`.
#[derive(Debug, Clone, Copy)]
enum Seat<T: geom_core::Real> {
    /// A plane mate: `d · t`, the target's offset along `d` less the
    /// copy's along its own mated direction.
    Depth(T),
    /// An axis mate: `t` across `d` is `foot − R · copy_foot`, the two
    /// lines' points nearest their spaces' origins (each across its
    /// line, so the difference is across `d`).
    Line {
        /// The target line's foot: a point of the line the mate's spin
        /// turns about.
        foot: Point3<T>,
        /// The copy's line's foot, in its own coordinates.
        copy_foot: Point3<T>,
    },
    /// A pivot mate: `t` is `point − R · copy_point`, the two poses' own
    /// points.
    Point {
        /// The target's point, on the line the mate's spin turns about.
        point: Point3<T>,
        /// The copy's point, in its own coordinates.
        copy_point: Point3<T>,
    },
    /// A direction mate fixes no translation.
    Free,
}

/// **Whether `pose` reads the opposite sense of its own direction**: an
/// odd count of flips along the poses it takes its sense from
/// ([`crate::pose::PoseDef::sensed_through`]) that reverse what it
/// reads ([`crate::pose::RoleRead::flip_reverses`]: a plane's or axis's
/// own flip, or a frame's under its y or z axis or its xy or zx plane),
/// carried poses walked through. The one spin turns about the target's
/// own direction, every flip along its definition undone, carried or
/// not.
#[must_use]
pub fn flipped<P>(doc: &crate::doc::Doc<P>, pose: crate::pose::RoleRead<crate::VarId>) -> bool {
    odd_flips(doc, pose, true)
}

/// **Whether the direction a mate equates the copy's with runs against
/// the target's own**, about which its one spin turns: its sense opposed,
/// or an odd count of flips along the target's definition, carried or
/// not ([`flipped`]), and not both.
#[must_use]
pub(crate) fn against<P>(doc: &crate::doc::Doc<P>, mate: &super::Mate) -> bool {
    flipped(doc, mate.to) != (mate.sense() == Some(super::MateSense::Opposed))
}

/// **Whether a sensed mate's side reads its own sense reversed** (D10
/// `[placement.mates]`), so it is refused: an odd count of flips along its
/// definition in this document, walked as [`flipped`] walks it up to a
/// copy's carried pose and no further, since a flip inside a carried pose
/// is that pose's own. `None` where no flip is refused.
///
/// Inside a carried pose two flips are refused all the same, where they are
/// odd ([`turned_beside`]): what cuts a line, and the axis a frame is built
/// through. They were once counted nowhere, and a document saved then holds
/// its spin the way that count left it. Read by this one, the copy would
/// turn the other way, and nothing would say so.
pub(crate) fn reversed_here<P>(
    doc: &crate::doc::Doc<P>,
    pose: crate::pose::RoleRead<crate::VarId>,
) -> Option<super::RefusedFlips> {
    let flips = super::RefusedFlips {
        outside: odd_flips(doc, pose, false),
        beside: turned_beside(doc, pose, Beside::Carried),
    };
    (flips.outside || flips.beside).then_some(flips)
}

/// **Whether `mate` stood a copy that turned and slid the other way along
/// its target**, before every flip was counted ([`reversed_here`]): its
/// `to` reads reversed by a flip that was counted nowhere, inside a carried
/// pose or not, and neither side was refused by those that were.
pub(crate) fn turned_the_other_way<P>(doc: &crate::doc::Doc<P>, mate: &super::Mate) -> bool {
    let uncounted = |pose| turned_beside(doc, pose, Beside::Everywhere);
    let refused = |pose| {
        let before = uncounted(pose) != turned_beside(doc, pose, Beside::Carried);
        odd_flips(doc, pose, false) != before
    };
    uncounted(mate.to) && !refused(mate.on) && !refused(mate.to)
}

/// Which flips [`turned_beside`] counts.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Beside {
    /// Those inside a carried pose alone.
    Carried,
    /// Every one.
    Everywhere,
}

/// Whether the flips along `pose`'s definition that turn a line over by
/// what cuts it, or a frame by the axis it is built through, are odd, of
/// those that `count` counts.
fn turned_beside<P>(
    doc: &crate::doc::Doc<P>,
    pose: crate::pose::RoleRead<crate::VarId>,
    count: Beside,
) -> bool {
    use crate::pose::{PoseDef, PoseRole};
    let Some(def) = doc.var(pose.read).and_then(|v| v.def().pose()) else {
        return false;
    };
    if pose.flip_reverses().is_none() {
        return false;
    }
    let beside = |next| {
        let before = count == Beside::Carried && odd_flips(doc, next, false);
        odd_flips(doc, next, true) != before
    };
    match def {
        // Taken with a direction, an axis is the line itself.
        PoseDef::Cut { pose: cut, by }
            if pose.role == Some(PoseRole::Line)
                && super::side_kind(doc, *cut) == Some(crate::VarKind::Plane) =>
        {
            turned_beside(doc, *cut, count) != beside(*by)
        }
        PoseDef::Through { axis, .. } => pose.flip_reverses() == Some(true) && beside(*axis),
        _ => {
            // Inside a carried pose every flip counts.
            let count = match def {
                PoseDef::Carried { .. } => Beside::Everywhere,
                _ => count,
            };
            def.sensed_through(&pose, |&read| doc.var(read).map(crate::Var::kind))
                .into_iter()
                .fold(false, |odd, next| odd != turned_beside(doc, next, count))
        }
    }
}

/// The flips along `pose`'s definition that reverse what it reads, odd:
/// [`flipped`]'s where `through_carried`, and up to a carried pose
/// ([`reversed_here`]) where not. The
/// read is carried down each pose its sense comes from
/// ([`crate::pose::PoseDef::sensed_through`]), so a plane read off a
/// frame's xy plane counts the frame's flips, and the line of a flag cut
/// from two planes both planes'. Each read is walked once, however many
/// read it.
fn odd_flips<P>(
    doc: &crate::doc::Doc<P>,
    pose: crate::pose::RoleRead<crate::VarId>,
    through_carried: bool,
) -> bool {
    use crate::pose::{PoseDef, RoleRead};
    type Walked = std::collections::BTreeMap<RoleRead<crate::VarId>, bool>;
    fn walk<P>(
        doc: &crate::doc::Doc<P>,
        read: RoleRead<crate::VarId>,
        through_carried: bool,
        walked: &mut Walked,
    ) -> bool {
        if let Some(&odd) = walked.get(&read) {
            return odd;
        }
        let odd = match (
            read.flip_reverses(),
            doc.var(read.read).and_then(|v| v.def().pose()),
        ) {
            (Some(_), Some(PoseDef::Carried { .. })) if !through_carried => false,
            (Some(reverses), Some(def)) => def
                .sensed_through(&read, |&read| doc.var(read).map(crate::Var::kind))
                .into_iter()
                .fold(
                    reverses && matches!(def, PoseDef::Flip { .. }),
                    |odd, next| odd ^ walk(doc, next, through_carried, walked),
                ),
            (None, _) | (_, None) => false,
        };
        walked.insert(read, odd);
        odd
    }
    walk(doc, pose, through_carried, &mut Walked::new())
}

/// **A bundle's spin about the target's own direction, as a link of the
/// chain** ([`spin_as_chain_turn`]): the target axis the link turns
/// about, the sign the spin reads along it, and the chain `x`, `y`, `z`
/// of the chart's constant turn `S·O`, each a whole number of quarter
/// turns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainTurn {
    /// The axis of the chain's last link, which the spin turns about.
    pub axis: TargetAxis,
    /// `+1` or `-1`: `rot(about, θ) = rot(axis, sign·θ)`.
    pub sign: i32,
    /// The chain `x`, `y`, `z` of `S·O`, in quarter turns.
    pub quarters: [i32; 3],
}

/// **The link of the chain `chain` that the spin of a bundle charted by
/// `charted` is, exactly, where it is one** (D10 `[placement.values]`).
/// The chart places its copy at `rot(about, θ)·S·O` ([`Chart`]); a chain
/// `x`, `y`, `z` places it at `Rz(γ)·Ry(β)·Rx(α)` ([`chain`]). The two
/// are one rotation about one line, link for link, exactly when:
///
/// - the chain is the three turns about `x`, `y` and `z` in that order,
///   so `z` is its last link, turning the whole copy about the target's
///   own `z`;
/// - `about` lies along `z` exactly ([`super::turn::aligned`]), so
///   `rot(about, θ) = Rz(s·θ)`;
/// - `S·O` is a signed permutation, so its own chain is a whole number of
///   quarter turns about each axis, read exactly; and it does not stand
///   `x` on `±z`, the chain's pole, where `γ` and `α` turn about one line
///   and the chain read gives the whole turn to `α`.
///
/// Then `rot(about, θ)·S·O = Rz(s·θ + q_z·¼)·Ry(q_y·¼)·Rx(q_x·¼)`. `None`
/// for every other chart and chain — no number decides it, and a caller
/// carries no value across a change of freedom the kernel does not state.
#[must_use]
pub fn spin_as_chain_turn<R>(charted: Charted<'_>, chain: &[Coord<R>]) -> Option<ChainTurn> {
    let spins: Vec<TargetAxis> = chain
        .iter()
        .filter_map(|coord| match coord {
            Coord::Spin(axis) => Some(*axis),
            Coord::SpinAbout(_) => Some(None),
            Coord::Slide(_) | Coord::SlideAlong(_) => None,
        })
        .collect::<Option<_>>()?;
    if spins != TargetAxis::ALL {
        return None;
    }
    let (d, copy_d, _) = Chart::<f64>::sides(charted.on, charted.to)?;
    let about = if charted.against { -d.get() } else { d.get() };
    if super::turn::aligned(about) != Some(TargetAxis::Z.index()) {
        return None;
    }
    let sign = if about.z > 0.0 { 1 } else { -1 };
    // `S·O`: the least turn carrying `O·copy_d` onto `d`, after `O`. A
    // signed permutation only where the least turn is none, `O·copy_d`
    // being `d` exactly.
    let n = charted.orient.apply(copy_d.get());
    if [n.x - d.get().x, n.y - d.get().y, n.z - d.get().z] != [0.0; 3] {
        return None;
    }
    let column = |axis: super::SignedAxis| {
        let mut v = [0; 3];
        v[axis.index()] = if axis.negative() { -1 } else { 1 };
        v
    };
    let o = [
        column(charted.orient.x()),
        column(charted.orient.y()),
        column(charted.orient.z()),
    ];
    // The pole: `x` carried onto `±z`.
    if o[0][2] != 0 {
        return None;
    }
    // `S·O = Rz(γ)·Ry(β)·Rx(α)` with `β` off the pole: `β` is `0` or a
    // half turn by where `x` lands, and `γ` the quarter turns from `x`
    // to the column's direction in the `xy` plane.
    let gamma: i32 = match (o[0][0], o[0][1]) {
        (1, 0) => 0,
        (0, 1) => 1,
        (-1, 0) => 2,
        (0, -1) => -1,
        _ => return None,
    };
    // Rz(−γ)·S·O = Ry(β)·Rx(α) carries `x` onto `x`: β = 0, and α the
    // quarter turns carrying `y` onto that turn's `y` column.
    let unturned = |v: [i32; 3]| -> [i32; 3] {
        // Rz(−γ) by quarter turns, exactly.
        let [x, y, z] = v;
        match gamma.rem_euclid(4) {
            0 => [x, y, z],
            1 => [y, -x, z],
            2 => [-x, -y, z],
            _ => [-y, x, z],
        }
    };
    let y = unturned(o[1]);
    let alpha = match (y[1], y[2]) {
        (1, 0) => 0,
        (0, 1) => 1,
        (-1, 0) => 2,
        (0, -1) => -1,
        _ => return None,
    };
    Some(ChainTurn {
        axis: TargetAxis::Z,
        sign,
        quarters: [alpha, 0, gamma],
    })
}

/// **How a chart's least turn is minted** ([`Chart::charted`]): decided
/// whole against the run's rounding reach, or as a selection under its
/// site, its pole verdict alone ([`RigidMotion::least_turn_selected`]).
#[derive(Debug, Clone, Copy)]
enum Mint {
    /// Its pole verdict and its conditioning, against this run.
    Decided(geom_core::Tol),
    /// Its pole verdict alone, as this decision.
    Selection(MateRead),
}

/// **Why a chart refused** ([`Chart::charted`]): the least turn at or
/// about its pole, which its caller names ([`MateFault::Backwards`] at a
/// placement's evaluation, a freedom unread at a gesture's read-back), or
/// a refusal the chart states itself.
#[derive(Debug)]
enum ChartRefusal {
    /// The least turn's pole verdict or conditioning refused.
    Pole,
    /// The least turn's conditioning refused under every orientation:
    /// its lever passes the run's rounding reach even at the one nearest
    /// the target ([`super::LeverRefusal::PastRoundingReach`]).
    Lever(Box<super::LeverRefusal>),
    /// The chart's own refusal.
    Kind(Box<NodeErrorKind>),
}

/// **The orientation nearest `orient` that puts the copy's mated
/// direction `copy_d` nearest the target's `d`** ([`Orientation::toward`],
/// read off their quoted midpoints: a choice, not a claim).
fn nearest<T: SolveScalar>(
    orient: Orientation,
    copy_d: UnitVec3<T>,
    d: UnitVec3<T>,
) -> Orientation {
    let q = |v: Vec3<T>| Vec3::new(v.x.quoted(), v.y.quoted(), v.z.quoted());
    orient.toward(q(copy_d.get()), q(d.get()))
}

/// **Whether no orientation decides the least turn's conditioning**: the
/// least turn minted at the orientation nearest the target ([`nearest`]),
/// whose chord from the pole is the longest any orientation gives, over
/// the same `lever`, refuses its conditioning
/// ([`RigidMotion::least_turn`]: `2·arm/|n + d|` against the run's
/// rounding reach, on its enclosure). Where it does, past the reach or
/// straddling it, the refusal is the lever's, not the pole band's
/// (`[placement.values]`: that band is about one pole, and its recourse is
/// an orientation to write, which here would refuse too).
///
/// Over a box an `IllConditioned` answer holds for every member, being
/// read at the least arm. A box that straddles the reach is told by the
/// same refusal, and a smaller one may still decide it: the refusal
/// carries no escalation, but the undecided conditioning is on the node's
/// escalation log, not final, and a drive reads that log before it reads
/// the node's failure (`drive::classify_replay`), so it splits.
fn past_rounding_reach<T: SolveScalar>(
    copy_d: UnitVec3<T>,
    d: UnitVec3<T>,
    orient: Orientation,
    lever: geom_core::ArmEnds,
    band: Band,
    tol: geom_core::Tol,
) -> Option<super::LeverRefusal> {
    let from = copy_d
        .signed_permutation(nearest(orient, copy_d, d).signed_permutation())
        .unwrap_or_else(|| unreachable!("an orientation is a permutation of the axes"));
    let about = geom_core::linalg::Point3::origin();
    match RigidMotion::least_turn(from, d, about, lever, MateRead::ChartNearest, band, tol) {
        Err(geom_core::TurnError::IllConditioned { lever, reach }) => {
            Some(super::LeverRefusal::PastRoundingReach { lever, reach })
        }
        // Straddling the reach: the lever's midpoint, read for the report.
        Err(geom_core::TurnError::ConditioningUndecided(_)) => {
            let chord = (from.get() + d.get()).norm().quoted();
            Some(super::LeverRefusal::PastRoundingReach {
                lever: 2.0 * lever.longest().length() / chord,
                reach: tol.rounding_reach().get(),
            })
        }
        Ok(_)
        | Err(
            geom_core::TurnError::Opposed
            | geom_core::TurnError::Undecided(_)
            | geom_core::TurnError::NonFinite(_),
        ) => None,
    }
}

/// **Why [`Chart::read`] refused**, before its caller names whose chart
/// it is: a placement's mate ([`MateFault::Backwards`]) or a face's chart
/// ([`crate::pose::PoseConstruction::FaceChartBackwards`]).
#[derive(Debug)]
pub(crate) enum ChartFault {
    /// The orientation is written backwards: the mated direction lies
    /// within the band about the least turn's pole.
    Backwards {
        /// The orientation nearest the one written that puts the copy's
        /// mated direction nearest the mated one.
        write: Orientation,
    },
    /// The turn cannot be levered: its arm is too short to decide an
    /// angle over ([`Arm::decides_over`]), or its lever passes the run's
    /// rounding reach under every orientation
    /// ([`super::LeverRefusal::PastRoundingReach`]).
    Unleverable(Box<super::LeverRefusal>),
    /// The chart's own refusal.
    Kind(Box<NodeErrorKind>),
}

impl ChartFault {
    /// The fault as a placement's mate `mate`, written under `orient`,
    /// names it.
    fn of_mate(self, mate: MateRef, orient: Orientation) -> NodeErrorKind {
        match self {
            Self::Backwards { write } => NodeErrorKind::Mate(Box::new(MateFault::Backwards {
                mate,
                orient,
                write,
            })),
            Self::Unleverable(refusal) => {
                NodeErrorKind::Mate(Box::new(MateFault::Unleverable { mate, refusal }))
            }
            Self::Kind(kind) => *kind,
        }
    }
}

impl<T: SolveScalar> Chart<T> {
    /// **The chart of `mate`, equating `on` with `to`**, both read in
    /// the target space, under its orientation. `None` for a point or a
    /// frame mate, which fixes no one direction.
    ///
    /// # Errors
    ///
    /// [`MateFault::Backwards`] in the band about the least turn's pole;
    /// [`MateFault::Unleverable`] over an arm too short to decide an
    /// angle, or a lever past the rounding reach under every orientation;
    /// a direction the band cannot mint.
    #[allow(clippy::too_many_arguments)] // the mate's two poses and its seat, the arm, and the run
    pub(crate) fn of(
        mate: MateRef,
        on: &PoseValue<T>,
        to: &PoseValue<T>,
        against: bool,
        orient: Orientation,
        arm: Arm,
        band: Band,
        tol: geom_core::Tol,
    ) -> Result<Option<Self>, NodeErrorKind> {
        Self::read(on, to, against, orient, arm, band, tol)
            .map_err(|fault| fault.of_mate(mate, orient))
    }

    /// **[`Self::of`] as a selection** made as `read` ([`Self::selected`]):
    /// a datum's mint, its pole decided over the session box and its
    /// conditioning left to its readers ([`DatumChart`]).
    ///
    /// # Errors
    ///
    /// As [`Self::of`], less the conditioning's.
    #[allow(clippy::too_many_arguments)] // as `of`, and the site
    pub(crate) fn selected_of(
        mate: MateRef,
        on: &PoseValue<T>,
        to: &PoseValue<T>,
        against: bool,
        orient: Orientation,
        arm: Arm,
        band: Band,
        read: MateRead,
    ) -> Result<Option<Self>, NodeErrorKind> {
        Self::read_as(on, to, against, orient, arm, band, Mint::Selection(read))
            .map_err(|fault| fault.of_mate(mate, orient))
    }

    /// **The chart of a mate equating `on` with `to`**, as [`Self::of`]
    /// reads it, its refusal naming no mate: what a placement and a
    /// face's chart ([`FaceChart`]) both read.
    ///
    /// # Errors
    ///
    /// [`ChartFault::Backwards`] in the band about the least turn's pole,
    /// naming the orientation to write; [`ChartFault::Unleverable`] over
    /// an arm too short to decide an angle, or a lever past the rounding
    /// reach under every orientation; [`ChartFault::Kind`] a direction
    /// the band cannot mint.
    pub(crate) fn read(
        on: &PoseValue<T>,
        to: &PoseValue<T>,
        against: bool,
        orient: Orientation,
        arm: Arm,
        band: Band,
        tol: geom_core::Tol,
    ) -> Result<Option<Self>, ChartFault> {
        Self::read_as(on, to, against, orient, arm, band, Mint::Decided(tol))
    }

    /// **[`Self::read`] as a selection**: its least turn's pole verdict
    /// alone, as `read`, with no conditioning
    /// ([`RigidMotion::least_turn_selected`]): a read made before the
    /// extent it is consumed over exists, whose conditioning the carriage
    /// that consumes it decides (the geom-core README, "Float rounding").
    /// The same turn, every bit.
    ///
    /// # Errors
    ///
    /// As [`Self::read`].
    pub(crate) fn selected(
        on: &PoseValue<T>,
        to: &PoseValue<T>,
        orient: Orientation,
        arm: Arm,
        band: Band,
        read: MateRead,
    ) -> Result<Option<Self>, ChartFault> {
        Self::read_as(on, to, false, orient, arm, band, Mint::Selection(read))
    }

    /// [`Self::read`], its conditioning decided against `tol`'s rounding
    /// reach, or, as a selection under a site, none ([`Self::selected`]).
    /// An arm too short to decide an angle over refuses before the pole
    /// verdict ([`Arm::decides_over`]), which would read every pair
    /// opposed over it.
    fn read_as(
        on: &PoseValue<T>,
        to: &PoseValue<T>,
        against: bool,
        orient: Orientation,
        arm: Arm,
        band: Band,
        tol: Mint,
    ) -> Result<Option<Self>, ChartFault> {
        let Some((d, copy_d, seat)) = Self::sides(on, to) else {
            return Ok(None);
        };
        let arm = arm
            .decides_over(band)
            .map_err(|refusal| ChartFault::Unleverable(Box::new(refusal)))?;
        // The bundle's arm is an `f64` bound, and the turn decides over it as one.
        let lever = arm.lever();
        Self::charted(d, copy_d, seat, against, orient, lever, band, tol)
            .map(Some)
            .map_err(|refusal| match refusal {
                ChartRefusal::Pole => ChartFault::Backwards {
                    write: nearest(orient, copy_d, d),
                },
                ChartRefusal::Lever(refusal) => ChartFault::Unleverable(refusal),
                ChartRefusal::Kind(kind) => ChartFault::Kind(kind),
            })
    }

    /// What a mate fixing a direction reads of its two poses
    /// ([`mated_direction`]), as the chart holds it.
    fn sides(on: &PoseValue<T>, to: &PoseValue<T>) -> Option<(UnitVec3<T>, UnitVec3<T>, Seat<T>)> {
        let mated = mated_direction(on, to)?;
        let seat = match mated.hold {
            MatedHold::Plane {
                copy_offset,
                offset,
            } => Seat::Depth(offset - copy_offset),
            MatedHold::Line { copy_foot, foot } => Seat::Line { foot, copy_foot },
            MatedHold::Point { point, copy_point } => Seat::Point { point, copy_point },
            MatedHold::Free => Seat::Free,
        };
        Some((mated.dir, mated.copy_dir, seat))
    }

    /// **The chart of the two directions**: the least turn carrying where
    /// `orient` puts the copy's mated direction onto `d`, decided over
    /// `lever` (its pole verdict and, against `tol`, its conditioning,
    /// [`RigidMotion::least_turn`]; as a selection under a site its pole verdict alone,
    /// [`RigidMotion::least_turn_selected`]), refusing
    /// [`ChartRefusal::Pole`] where either refuses, or
    /// [`ChartRefusal::Lever`] where no orientation clears the
    /// conditioning over `lever` ([`past_rounding_reach`]). `lever` is
    /// every decision the turn makes; the chart's slides are decided at
    /// the placement, over the session box ([`slide_lever`]). A
    /// placement levers the turn over its own arm; a gesture's read-back,
    /// with no bundle's arm in hand, over the session box.
    #[allow(clippy::too_many_arguments)]
    fn charted(
        d: UnitVec3<T>,
        copy_d: UnitVec3<T>,
        seat: Seat<T>,
        against: bool,
        orient: Orientation,
        lever: impl Into<geom_core::ArmEnds>,
        band: Band,
        tol: Mint,
    ) -> Result<Self, ChartRefusal> {
        let lever = lever.into();
        let degenerate = || {
            ChartRefusal::Kind(Box::new(NodeErrorKind::PoseDegenerate {
                construction: crate::pose::PoseConstruction::Chart,
            }))
        };
        let unit = |v: Vec3<T>| {
            UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band).map_err(|_| degenerate())
        };
        let from = copy_d
            .signed_permutation(orient.signed_permutation())
            .unwrap_or_else(|| unreachable!("an orientation is a permutation of the axes"));
        let n = from.get();
        let turn = {
            // The pole verdict and the conditioning, over the lever: the
            // one decided least-turn mint (`[placement.values]`); or, as a
            // selection, the pole verdict alone.
            let about = geom_core::linalg::Point3::origin();
            match tol {
                Mint::Decided(tol) => {
                    RigidMotion::least_turn(from, d, about, lever, MateRead::ChartPole, band, tol)
                }
                Mint::Selection(read) => {
                    RigidMotion::least_turn_selected(from, d, about, lever, read, band)
                }
            }
            .map_err(|e| match (e, tol) {
                (geom_core::TurnError::NonFinite(_), _) => degenerate(),
                // Any other refusal, at the pole or about it, is the band's
                // unless no orientation clears the conditioning.
                (_, Mint::Decided(tol)) => past_rounding_reach(copy_d, d, orient, lever, band, tol)
                    .map_or(ChartRefusal::Pole, |r| ChartRefusal::Lever(Box::new(r))),
                (_, Mint::Selection(_)) => ChartRefusal::Pole,
            })?
        };
        let aligned = super::turn::aligned(n);
        let across = match aligned {
            Some(_) => super::turn::across(n),
            None => unit(super::turn::across(n))?.get(),
        };
        Ok(Self {
            d,
            about: if against { -d } else { d },
            turn,
            n,
            aligned,
            orient,
            across,
            seat,
            band,
        })
    }

    /// A point of the mate's own line, for an axis or a pivot mate: the
    /// line its spin turns about.
    fn line(&self) -> Option<Point3<T>> {
        match self.seat {
            Seat::Line { foot: at, .. } | Seat::Point { point: at, .. } => Some(at),
            Seat::Depth(_) | Seat::Free => None,
        }
    }

    /// **The copy's translation along carried axis `a` that the mate
    /// fixes**, in closed form from its two values ([`Seat`]) and the
    /// placed map's linear part `r`, and the direction it is measured
    /// along ([`Self::frame_axis`]), where `n` is a target axis: `None`
    /// along a freedom the mate leaves.
    fn seated(&self, r: &Mat3<T>, a: usize) -> Option<(Vec3<T>, T)> {
        let j = self.aligned?;
        let along = self.frame_axis(a)?;
        let by = match self.seat {
            // The mated axis `j` is `d` in `n`'s sense.
            Seat::Depth(depth) if a == j => [self.n.x, self.n.y, self.n.z][j] * depth,
            Seat::Line { foot, copy_foot } if a != j => {
                let across = (foot - Point3::origin()) - *r * (copy_foot - Point3::origin());
                across.dot(along)
            }
            Seat::Depth(_) | Seat::Line { .. } | Seat::Point { .. } | Seat::Free => return None,
        };
        Some((along, by))
    }

    /// The spin of the copy at relative pose `m`: the angle about the
    /// target's own direction from the least turn's image of the
    /// reference direction to the copy's, as `m` carries it.
    fn spin(&self, linear: &Mat3<T>) -> T {
        let to = self.carried_of(self.across);
        let copy = *linear * self.orient.unapply(self.across);
        T::solve_atan2(to.cross(copy).dot(self.about.get()), to.dot(copy))
    }

    /// `S·e_a`: the target axis `a` as the least turn carries it.
    fn carried(&self, a: usize) -> Vec3<T> {
        match a {
            0 => self.turn.u(),
            1 => self.turn.v(),
            _ => self.turn.w(),
        }
        .get()
    }

    /// **The direction carried axis `a` runs in what the mate leaves**,
    /// where the carried axes are one frame there: `n` along a target
    /// axis `j`, or a mate leaving every translation. `None` where they
    /// are not. Its value is `S·e_a`; how it moves is its part in what
    /// the mate leaves ([`Self::part_left`]), which `S·e_a` leaves as soon
    /// as `n` leaves the axis:
    ///
    /// - beside a direction mate, all of `S·e_a`;
    /// - for `a = j`, the mated direction ([`Self::mated_axis`]);
    /// - for the other two, `S·e_a` with its part along `d` taken off,
    ///   which is `n_a`, zero in value.
    fn frame_axis(&self, a: usize) -> Option<Vec3<T>> {
        let carried = self.carried(a);
        match (self.seat, self.aligned) {
            (Seat::Free, _) => Some(carried),
            (_, Some(j)) if a == j => Some(self.mated_axis(j)),
            (_, Some(_)) => Some(super::solve::read_exactly(carried, || {
                carried - self.d.get() * [self.n.x, self.n.y, self.n.z][a]
            })),
            (_, None) => None,
        }
    }

    /// **The mated direction as the carried axis `j` that `n` lies
    /// along**: `S·e_j` in value, and `d` in `n`'s sense in how it moves.
    fn mated_axis(&self, j: usize) -> Vec3<T> {
        super::solve::read_exactly(self.carried(j), || {
            self.d.get() * [self.n.x, self.n.y, self.n.z][j]
        })
    }

    /// **What a slide along `coord` by `by` runs along on a chart whose
    /// carried axes are one frame** ([`Self::frame_axis`]): the carried
    /// axis, its direction and the value along that; `None` for a slide
    /// along no carried axis. A slide along the mated direction runs along
    /// `about = ±d`, so its value is signed by which.
    fn frame_slide<R>(&self, coord: &Coord<R>, by: T) -> Option<(usize, Vec3<T>, T)> {
        match coord {
            Coord::Slide(Some(axis)) => {
                let a = axis.index();
                Some((a, self.frame_axis(a)?, by))
            }
            Coord::Slide(None) => {
                let j = self.aligned?;
                // `n_j` is ±1 exactly, and `about` is `d` or `−d`
                // exactly: their signs read the same at every scalar.
                let along_d = [self.n.x, self.n.y, self.n.z][j].quoted() > 0.0;
                let same = along_d == (self.about.get().dot(self.d.get()).quoted() > 0.0);
                Some((
                    j,
                    self.mated_axis(j),
                    if same { by } else { T::zero() - by },
                ))
            }
            Coord::SlideAlong(_) | Coord::Spin(_) | Coord::SpinAbout(_) => None,
        }
    }

    /// `S·v`, from the carried axes.
    fn carried_of(&self, v: Vec3<T>) -> Vec3<T> {
        self.carried(0) * v.x + self.carried(1) * v.y + self.carried(2) * v.z
    }

    /// **`S·O`, the constant turn**: the copy's axes carried onto the
    /// target's by the orientation and the least turn — the least turn's
    /// own axes, signed and permuted as the orientation puts them
    /// ([`RigidMotion::with_signed_axes`]), so nothing is decided.
    fn least(&self) -> RigidMotion<T> {
        let signed = |a: super::SignedAxis| (a.index(), a.negative());
        self.turn
            .with_signed_axes(signed(self.orient.x()), signed(self.orient.y()))
            .unwrap_or_else(|| unreachable!("an orientation's x and y are two axes"))
    }

    /// The turn of every map whose spin is `by`: `rot(a, by)·S·O`, `a`
    /// the target's own direction, each axis of [`Self::least`] spun
    /// ([`RigidMotion::spun_about`]).
    fn turned(&self, by: Angle<T>) -> Result<RigidMotion<T>, NodeErrorKind> {
        self.least()
            .spun_about(self.about, by)
            .map_err(NodeErrorKind::Motion)
    }

    /// **The copy's map at spin `by` and the translation `shift` before
    /// [`Self::least`]**: the shift, then the turn by `by` about the
    /// target's own direction, each composed as a motion, so nothing
    /// re-derives its rigidity from its entries and nothing is decided.
    fn head_at(&self, by: Angle<T>, shift: Vec3<T>) -> Option<RigidMotion<T>> {
        let turn = RigidMotion::rotation_by(self.about, by).ok()?;
        RigidMotion::translation(shift).ok()?.compose(turn).ok()
    }
}

impl<T: SolveScalar> Chart<T> {
    /// **`v` within what the mate leaves of the copy's translation**: its
    /// part across `d` beside a plane mate, along `d` beside an axis
    /// mate, none of it beside a pivot mate, all of it beside a direction
    /// mate.
    fn part_left(&self, v: Vec3<T>) -> Vec3<T> {
        let d = self.d.get();
        match self.seat {
            Seat::Depth(_) => v - d * d.dot(v),
            Seat::Line { .. } => d * d.dot(v),
            Seat::Point { .. } => Vec3::zero(),
            Seat::Free => v,
        }
    }

    /// **The unit direction a slide `coord` runs along, in what the mate
    /// leaves** (D10 `[placement.values]`), `line` the line it reads:
    ///
    /// - the mated direction, the target's own (`about`);
    /// - a target axis as the least turn carries it, which lies in what
    ///   the mate leaves where the source's mated direction is one of its
    ///   axes (or the mate leaves every translation), and otherwise runs
    ///   along its part there, a direction of the source's geometry alone,
    ///   so the set's span ([`span`]) is decided once;
    /// - a direction read off a body, `read` its line and the slide's
    ///   written value, running along its part in what the mate leaves,
    ///   admitted where the stand-off that value would leave off the mate
    ///   is within the band: the value times the direction's tilt out of
    ///   what the mate leaves, `v·(u·d)` beside a plane mate and
    ///   `|v|·|d × u|` beside an axis mate, a length, so no arm. It is
    ///   decided at evaluation, since the direction moves with its body.
    ///
    /// # Errors
    ///
    /// [`NoChartWhy::ReadSlidesDoNotSpan`] for a read direction whose
    /// stand-off is not within the band, or whose part in what the mate
    /// leaves the band cannot mint (one along `d` beside a plane mate, at
    /// any value).
    pub(crate) fn slide_direction<R>(
        &self,
        coord: &Coord<R>,
        read: Option<(crate::pose::AxisLine<T>, T)>,
    ) -> Result<Heading<T>, NoChartWhy> {
        let unit = |v: Vec3<T>, why: NoChartWhy| {
            UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, self.band)
                .map(|u| Heading {
                    dir: u.get(),
                    frame: false,
                })
                .map_err(|_| why)
        };
        match coord {
            Coord::Slide(None) => Ok(Heading {
                dir: self.about.get(),
                frame: false,
            }),
            Coord::Slide(Some(axis)) => {
                let a = axis.index();
                match self.frame_axis(a) {
                    Some(dir) => Ok(Heading { dir, frame: true }),
                    None => unit(
                        self.part_left(self.carried(a)),
                        NoChartWhy::SlidesDoNotSpan {
                            along: None,
                            write: super::turn::slides_left_along(self.left(), self.n),
                        },
                    ),
                }
            }
            Coord::SlideAlong(_) => {
                let Some((line, by)) = read else {
                    unreachable!("a slide along a read direction is evaluated with its line")
                };
                let u = line.dir().get();
                let d = self.d.get();
                let stand_off = match self.seat {
                    Seat::Depth(_) => Some(by * d.dot(u)),
                    Seat::Line { .. } => Some(off_a_line(d, u, by)),
                    Seat::Point { .. } => Some(by),
                    Seat::Free => None,
                };
                if let Some(stand_off) = stand_off {
                    within_what_is_left(stand_off, self.band)?;
                }
                unit(self.part_left(u), NoChartWhy::ReadSlidesDoNotSpan)
            }
            Coord::Spin(_) | Coord::SpinAbout(_) => unreachable!("a spin runs along no direction"),
        }
    }

    /// How many translations the mate leaves.
    fn left(&self) -> usize {
        match self.seat {
            Seat::Depth(_) => 2,
            Seat::Line { .. } => 1,
            Seat::Point { .. } => 0,
            Seat::Free => 3,
        }
    }

    /// **Whether the carried axes are one frame in what the mate
    /// leaves**: `n` a target axis, so the mated direction is the axis `S`
    /// puts on it, or the mate leaving every translation.
    fn frame_lane(&self) -> bool {
        self.aligned.is_some() || matches!(self.seat, Seat::Free)
    }

    /// **The carried axis each of `coords` slides along**: a target
    /// axis's own, and the mated direction's where `n` is a target axis
    /// ([`Self::aligned`]). `None` where any slides along no carried axis.
    fn carried_axes<'c, R: 'c>(
        &self,
        coords: impl IntoIterator<Item = &'c Coord<R>>,
    ) -> Option<Vec<usize>> {
        coords
            .into_iter()
            .map(|c| match c {
                Coord::Slide(Some(axis)) => Some(axis.index()),
                Coord::Slide(None) => self.aligned,
                Coord::SlideAlong(_) | Coord::Spin(_) | Coord::SpinAbout(_) => None,
            })
            .collect()
    }

    /// **How the slides along `coords`, running along `heads`, span what
    /// the mate leaves**: the one verdict the settle admits them by and
    /// the read-back reads them by. Where each runs along a carried axis
    /// of one frame there ([`Self::frame_lane`], [`Self::carried_axes`]),
    /// their determinant there is `±1` or `0` exactly, so it is read with
    /// no verdict: they are admitted where they are distinct target axes
    /// among those the mate leaves ([`super::turn::slides_left_along`]).
    /// Every other set is decided by [`span`]. `None` where they are not
    /// admitted.
    fn span<'c, R: 'c>(
        &self,
        coords: impl IntoIterator<Item = &'c Coord<R>>,
        heads: &[Heading<T>],
    ) -> Option<Span<T>> {
        match self.carried_axes(coords) {
            Some(axes) if self.frame_lane() => {
                let leaves = super::turn::slides_left_along(self.left(), self.n);
                let written = super::SlideAxes::of(axes.iter().map(|&a| TargetAxis::of_index(a)));
                (written.len() == axes.len() && written.axes().all(|a| leaves.contains(a)))
                    .then_some(Span::Frame)
            }
            _ => span(heads, self.d.get(), self.band),
        }
    }
}

/// **A slide's direction, as the settle runs it**: a unit direction in
/// what the mates leave, and whether it is one of one orthonormal frame's
/// axes there (the chart's carried axes, or the target space's own with
/// no mate), where the copy's part along the slides is their dot
/// products ([`by_dots`]). A read direction is never one.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Heading<T: geom_core::Real> {
    /// The direction.
    dir: Vec3<T>,
    /// Whether it is an axis of the chart's own frame.
    frame: bool,
}

/// **The lever a placement's slide verdicts other than the stand-off
/// are decided over**: the session box (`[placement.values]`), at the
/// placement, a datum's and a copy's alike, since the freedom ranges
/// wherever the copy may stand and no geometry of it is in hand. The
/// verdicts claim a definite sign, so the box is read from below, as its
/// half-width.
fn slide_lever() -> geom_core::Lever<f64> {
    geom_core::Lever::session_box()
}

/// **Whether `heads` are independent** ([`span`]).
fn independent<T: SolveScalar>(heads: &[Heading<T>], d: Vec3<T>, band: Band) -> bool {
    span(heads, d, band).is_some()
}

/// **How `heads` span what they run in, decided**: as many as the space
/// they span (a line, a plane across `d`, or every direction), their
/// determinant there decided nonzero, levered over the session box
/// ([`slide_lever`]); `None` where it is not, or for more than three. One
/// direction is decided before it is here: its heading is minted as a
/// unit direction ([`Chart::slide_direction`]), and beside an axis mate,
/// for a carried axis off a frame or a read direction, that mint of its
/// part along `d` (`topo::PoseQueryRead::UnitNorm` over the band, unlevered) is its
/// span verdict.
fn span<T: SolveScalar>(heads: &[Heading<T>], d: Vec3<T>, band: Band) -> Option<Span<T>> {
    let (det, across) = match *heads {
        [] | [_] => return Some(Span::Lone),
        // `b·(d × a)`: the pivot [`coordinates`] divides by.
        [a, b] => {
            let det = b.dir.dot(d.cross(a.dir));
            (
                det,
                Span::Across2 {
                    a: a.dir,
                    b: b.dir,
                    det,
                },
            )
        }
        [a, b, c] => (
            a.dir.dot(b.dir.cross(c.dir)),
            Span::Across3([a.dir, b.dir, c.dir]),
        ),
        _ => return None,
    };
    matches!(
        geom_core::k_stats::decide(
            MateRead::SlidesIndependent,
            Margin::levered_at(det, slide_lever()),
            band,
        ),
        Ok(Sign::Positive | Sign::Negative)
    )
    .then_some(across)
}

/// **How a set of slides spans what the mate leaves** ([`Chart::span`]):
/// held only where it does, so a solve along them is posed.
#[derive(Debug, Clone, Copy)]
enum Span<T: geom_core::Real> {
    /// No direction, or one: its heading's mint is its verdict
    /// ([`span`]).
    Lone,
    /// Carried axes of one frame, the target axes the mate leaves: read
    /// exactly.
    Frame,
    /// Two directions, `b·(d × a)` decided nonzero.
    Across2 { a: Vec3<T>, b: Vec3<T>, det: T },
    /// Three directions, their determinant decided nonzero.
    Across3([Vec3<T>; 3]),
}

/// **Whether `t`'s coordinates along `heads` are their dot products**:
/// one direction, or the axes of one orthonormal frame. The settle runs
/// these through the dot path and every other set through the sum
/// ([`settle`]); a read-back reads them without a solve
/// ([`coordinates`]).
fn by_dots<T: geom_core::Real>(heads: &[Heading<T>]) -> bool {
    heads.len() < 2 || heads.iter().all(|h| h.frame)
}

/// **The coordinates of `t` along `heads`**, its part in the space they
/// span, given how they span it (`span`, `d` the direction it reads two
/// of them across): their dot products along one direction or none
/// ([`Span::Lone`]) or the axes of one frame ([`Span::Frame`],
/// orthonormal exactly), else a solve whose replay `Σ xₖ·uₖ` lands
/// within a few ulp of `|x|` of `t`'s part however near the directions
/// stand. Two across `d` are solved triangularly on `u₁` and `d × u₁`,
/// `t`'s part along `d` read nowhere, dividing by [`span`]'s own
/// determinant; three by Gaussian elimination with partial pivoting.
fn coordinates(heads: &[Heading<f64>], span: Span<f64>, d: Vec3<f64>, t: Vec3<f64>) -> Vec<f64> {
    match span {
        Span::Lone | Span::Frame => heads.iter().map(|h| h.dir.dot(t)).collect(),
        Span::Across2 { a, b, det } => {
            let y = t.dot(d.cross(a)) / det;
            vec![t.dot(a) - y * b.dot(a), y]
        }
        Span::Across3(cols) => pivoted_solve(cols, t).to_vec(),
    }
}

/// **`x` with `Σ xₖ·colsₖ = t`**, by Gaussian elimination with partial
/// pivoting, backward stable: the replay misses `t` by a few ulp of `|x|`.
/// The caller has decided the columns independent ([`span`]).
fn pivoted_solve(cols: [Vec3<f64>; 3], t: Vec3<f64>) -> [f64; 3] {
    let row = |i: usize| {
        let at = |v: Vec3<f64>| [v.x, v.y, v.z][i];
        [at(cols[0]), at(cols[1]), at(cols[2]), at(t)]
    };
    let mut m = [row(0), row(1), row(2)];
    for k in 0..2 {
        let mut p = k;
        for i in k + 1..3 {
            if m[i][k].abs() > m[p][k].abs() {
                p = i;
            }
        }
        m.swap(k, p);
        let pivot = m[k];
        for r in m.iter_mut().skip(k + 1) {
            let f = r[k] / pivot[k];
            for (x, q) in r.iter_mut().zip(pivot).skip(k) {
                *x -= f * q;
            }
        }
    }
    let x2 = m[2][3] / m[2][2];
    let x1 = (m[1][3] - m[1][2] * x2) / m[1][1];
    let x0 = (m[0][3] - m[0][1] * x1 - m[0][2] * x2) / m[0][0];
    [x0, x1, x2]
}

/// **The line a value reads**, read in the target space: an axis's
/// line, or a direction's through the origin.
pub(crate) fn heading_of<T: geom_core::Real>(pose: &PoseValue<T>) -> crate::pose::AxisLine<T> {
    match pose {
        PoseValue::Axis(line) => *line,
        PoseValue::Direction { dir } => crate::pose::AxisLine::through(Point3::origin(), *dir),
        PoseValue::Point { .. }
        | PoseValue::Plane { .. }
        | PoseValue::Pivot { .. }
        | PoseValue::Flag(_)
        | PoseValue::Frame(_) => {
            unreachable!("a value's seat admits a direction or an axis, which the doors check")
        }
    }
}

/// **What a mate fixing one direction reads of its two poses**
/// ([`mated_direction`]): the mated direction (the target's, its flip
/// the contact's sense), the copy's in its own coordinates, and what
/// the target holds of the copy's mated point.
#[derive(Debug, Clone, Copy)]
pub struct MatedDirection<T: geom_core::Real> {
    /// The target's direction.
    pub dir: UnitVec3<T>,
    /// The copy's direction, in its own coordinates.
    pub copy_dir: UnitVec3<T>,
    /// What the target holds of the copy's mated point.
    pub hold: MatedHold<T>,
}

/// **What a mate fixing one direction holds of the copy's mated point**.
#[derive(Debug, Clone, Copy)]
pub enum MatedHold<T: geom_core::Real> {
    /// Two planes: the copy's plane at `copy_offset` along its normal,
    /// held on the target's at `offset` along its own.
    Plane {
        /// The copy's plane's offset, in its own coordinates.
        copy_offset: T,
        /// The target's plane's offset.
        offset: T,
    },
    /// Two axes: the copy's line through `copy_foot`, held on the
    /// target's through `foot`, each its point nearest its origin.
    Line {
        /// The copy's line's foot, in its own coordinates.
        copy_foot: Point3<T>,
        /// The target's line's foot.
        foot: Point3<T>,
    },
    /// Two pivots: the copy's point, held on the target's.
    Point {
        /// The copy's point, in its own coordinates.
        copy_point: Point3<T>,
        /// The target's point.
        point: Point3<T>,
    },
    /// Two directions: no point is held.
    Free,
}

/// **What a mate equating `on` with `to` fixes**, where it fixes one
/// direction (two planes, two axes, two pivots, two directions): the one
/// reading of a mate's poses the value chart ([`read_back`]) and a
/// gesture's seat ([`super::seat`]) both take. `None` for a point, a flag
/// or a frame mate.
#[must_use]
pub fn mated_direction<T: geom_core::Real>(
    on: &PoseValue<T>,
    to: &PoseValue<T>,
) -> Option<MatedDirection<T>> {
    let (dir, copy_dir, hold) = match (on, to) {
        (
            PoseValue::Plane {
                normal: o,
                offset: c_on,
            },
            PoseValue::Plane {
                normal: t,
                offset: c_to,
            },
        ) => (
            *t,
            *o,
            MatedHold::Plane {
                copy_offset: *c_on,
                offset: *c_to,
            },
        ),
        (PoseValue::Direction { dir: o }, PoseValue::Direction { dir: t }) => {
            (*t, *o, MatedHold::Free)
        }
        (PoseValue::Axis(copy), PoseValue::Axis(target)) => (
            target.dir(),
            copy.dir(),
            MatedHold::Line {
                copy_foot: copy.foot(),
                foot: target.foot(),
            },
        ),
        (PoseValue::Pivot { point: p, dir: o }, PoseValue::Pivot { point: q, dir: t }) => (
            *t,
            *o,
            MatedHold::Point {
                copy_point: *p,
                point: *q,
            },
        ),
        _ => return None,
    };
    Some(MatedDirection {
        dir,
        copy_dir,
        hold,
    })
}

/// **A mate fixing a direction, or a flag's line, as its values are read
/// on it** ([`read_back`]):
/// its two poses, `to` as the mate equates it (its sense applied,
/// [`super::MateSense::mated`]), whether that runs against the target's own
/// direction ([`against`]), and its orientation.
#[derive(Debug, Clone, Copy)]
pub struct Charted<'a> {
    /// The copy's pose, in its own coordinates.
    pub on: &'a PoseValue<f64>,
    /// The target's pose as the mate equates it, in the target space.
    pub to: &'a PoseValue<f64>,
    /// Whether `to` runs against the target's own direction
    /// ([`against`]).
    pub against: bool,
    /// The mate's orientation.
    pub orient: Orientation,
}

/// **The number each freedom of `coords` reads where the copy stands
/// at relative pose `at`** (D10 `[placement.values]`), by the one chart
/// a placement is placed by: where `chart` names the mate fixing a
/// direction, the spin about the target's own direction and the slides
/// its chart runs along; where it names a flag mate, the slide along the
/// target's line; with none, the slides along the target space's
/// axes and the chain of spins about them, read where the chain is the
/// three turns about `x`, `y` and `z` in that order. The slides are read
/// together, as the coordinates of where the copy stands, from where
/// the mates seat it, along their directions ([`settle`]). A freedom the
/// chart does not read at `at` reads `None`: a link of a chain in
/// another order, a spin about the target's direction with no mate
/// fixing one, any freedom of a chart refused at its pole, every slide
/// beside one that reads a direction off a body or spins about a read
/// axis, whose line the caller does not hold, and every slide of a set
/// whose span the settle refuses, by its own verdict ([`Chart::span`]).
/// So a gesture that stands a copy somewhere writes the values that
/// place it there through the chart that will place it, never a second
/// spelling of it.
#[must_use]
pub fn read_back<R>(
    chart: Option<Charted<'_>>,
    at: &Affine3<f64>,
    coords: &[Coord<R>],
    band: Band,
    tol: geom_core::Tol,
) -> Vec<Option<f64>> {
    // A read direction, or a chain link about a read line off the origin
    // (whose turn moves the origin), is a line the caller does not hold.
    let reads_a_direction = coords
        .iter()
        .any(|c| matches!(c, Coord::SlideAlong(_) | Coord::SpinAbout(_)));
    let Some(charted) = chart else {
        let chain = chain_read(&at.linear, coords);
        return coords
            .iter()
            .map(|coord| match coord {
                Coord::Slide(Some(axis)) if !reads_a_direction => {
                    Some([at.translation.x, at.translation.y, at.translation.z][axis.index()])
                }
                Coord::Spin(Some(axis)) => chain.map(|turns| turns[axis.index()]),
                Coord::Slide(_)
                | Coord::SlideAlong(_)
                | Coord::Spin(None)
                | Coord::SpinAbout(_) => None,
            })
            .collect();
    };
    if let (PoseValue::Flag(_), PoseValue::Flag(to)) = (charted.on, charted.to) {
        let line = to.own_line(charted.against);
        let by = FlagSlide::number(line, Point3::origin() + at.translation);
        return coords
            .iter()
            .map(|c| matches!(c, Coord::Slide(None)).then_some(by))
            .collect();
    }
    // The read is of a pose the caller stands the copy at, with no
    // bundle's arm in hand: the least turn is decided over the session
    // box, which refuses widest (about 4e-4 rad from the pole at the
    // default ε), so a freedom read here is one the placement's
    // evaluation, over its own arm, reads too. That is conservative and
    // costs no gesture: the seat writes the nearest orientation, so no
    // gesture lands that near the pole. Threading the copy's reach in
    // from the caller is
    // `work/onehome/the-gesture-read-back-decides-its-least-turn-over-the-session-box.md`.
    let read = Chart::<f64>::sides(charted.on, charted.to).and_then(|(d, copy_d, seat)| {
        Chart::charted(
            d,
            copy_d,
            seat,
            charted.against,
            charted.orient,
            geom_core::Lever::session_box(),
            band,
            Mint::Decided(tol),
        )
        .ok()
    });
    // The slides, read together along the directions the chart runs
    // them, where the settle's span verdict passes.
    let slid: Option<Vec<f64>> = read.and_then(|chart| {
        if reads_a_direction {
            return None;
        }
        let slides = coords.iter().filter(|c| c.is_slide());
        let dirs = slides
            .clone()
            .map(|c| chart.slide_direction(c, None).ok())
            .collect::<Option<Vec<_>>>()?;
        let span = chart.span(slides, &dirs)?;
        Some(coordinates(&dirs, span, chart.d.get(), at.translation))
    });
    let mut slides = slid.into_iter().flatten();
    coords
        .iter()
        .map(|coord| {
            let chart = read?;
            match coord {
                Coord::Spin(None) => Some(chart.spin(&at.linear)),
                Coord::Slide(_) | Coord::SlideAlong(_) => slides.next(),
                Coord::Spin(Some(_)) | Coord::SpinAbout(_) => None,
            }
        })
        .collect()
}

/// **The chain `x`, `y`, `z` that turns as `r` does**, each about the
/// target space's own axis, the first written the first made ([`chain`]):
/// `r = Rz·Ry·Rx`. `None` where `coords` spells another chain.
fn chain_read<R>(r: &Mat3<f64>, coords: &[Coord<R>]) -> Option<[f64; 3]> {
    let spun: Vec<TargetAxis> = coords
        .iter()
        .filter_map(|coord| match coord {
            Coord::Spin(axis) => Some(*axis),
            Coord::SpinAbout(_) => Some(None),
            Coord::Slide(_) | Coord::SlideAlong(_) => None,
        })
        .collect::<Option<_>>()?;
    if spun != TargetAxis::ALL {
        return None;
    }
    Some(chain_turns(r))
}

/// **The chain `x`, `y`, `z` that turns as `r` does** (D10
/// `[placement.values]`): `r = Rz(γ)·Ry(β)·Rx(α)`, each turn about the
/// target space's own axis, the first written the first made
/// ([`chain`]), answered `[α, β, γ]`. At the chain's pole (`x` carried
/// onto `±z`, `cos β = 0`) only `α ± γ` is fixed, and the whole turn is
/// read as `α` with `γ = 0`. The one reading of a turn as a chain: every
/// gesture that writes a frame's turns as values reads them here.
#[must_use]
pub fn chain_turns(r: &Mat3<f64>) -> [f64; 3] {
    // Column k is `r·e_k`, so the entry at row i, column k is `r.ck[i]`.
    let cos_beta = libm::hypot(r.c0.x, r.c0.y);
    // atan2: user — an angle the user states or reads
    let beta = geom_core::Real::atan2(-r.c0.z, cos_beta);
    // bare-rounding: pose — a pose read at rounding's zero, owed a decision at the band.
    let (alpha, gamma) = if cos_beta > f64::EPSILON.sqrt() {
        // atan2: user — an angle the user states or reads
        (
            geom_core::Real::atan2(r.c1.z, r.c2.z),
            geom_core::Real::atan2(r.c0.y, r.c0.x),
        )
    } else {
        // atan2: user — an angle the user states or reads
        (geom_core::Real::atan2(-r.c2.y, r.c1.y), 0.0)
    };
    [alpha, beta, gamma]
}

/// **Whom a value's refusal names** ([`settle`]): a placement's
/// constraint ([`MateRef`]), or one of a face's chart's values
/// ([`FaceValue`]). Ordered, so the values of one freedom settle in one
/// order whatever order they are listed in.
pub(crate) trait ValueAt: Copy + Ord {
    /// The refusal of this value's slide, which does not span what the
    /// mate leaves.
    fn no_chart(self, why: NoChartWhy) -> NodeErrorKind;
}

impl ValueAt for MateRef {
    fn no_chart(self, why: NoChartWhy) -> NodeErrorKind {
        NodeErrorKind::Mate(Box::new(MateFault::NoChart { value: self, why }))
    }
}

/// **One of a face's chart's values** ([`FaceChart`]): its spin, or
/// one of its two slides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum FaceValue {
    /// The spin about the face's outward normal.
    Spin,
    /// A slide, along the target axis it runs along.
    Slide(TargetAxis),
}

impl ValueAt for FaceValue {
    fn no_chart(self, why: NoChartWhy) -> NodeErrorKind {
        unreachable!(
            "a face's chart slides along the two target axes its orientation leaves, which span \
             the face's plane: {self:?} refused {why:?}"
        )
    }
}

/// **One value, read**: its address, its freedom and its number at
/// the evaluation's scalar.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ReadValue<T: geom_core::Real, A = MateRef> {
    /// The value's address.
    pub(crate) value: A,
    /// Its freedom.
    pub(crate) coord: Coord,
    /// Its number.
    pub(crate) by: T,
    /// The fraction of a turn a spin's number is written as, where it
    /// is one ([`crate::expr::VarEnv::turns`]).
    pub(crate) turns: Option<crate::expr::Ratio>,
    /// The line the direction or axis it reads stands on, in the target
    /// space, where it reads one ([`heading_of`]).
    pub(crate) line: Option<crate::pose::AxisLine<T>>,
}

impl<T: geom_core::Real, A> ReadValue<T, A> {
    /// A spin's number as an angle, with the form it was written in.
    fn angle(&self) -> Angle<T> {
        crate::expr::angle_of(self.by, self.turns)
    }
}

/// **A chain of spins** (D10 `[placement.values]`), in the order the
/// bundle lists them, the first written the first made: each about one
/// of the target space's own axes through the origin, or about an
/// `Axis` read in the target space — about its line where `on_lines`,
/// about its direction through the origin beside a lone point mate,
/// whose chain turns about the mated point. Composed as motions, so
/// nothing is decided; `None` for a chain of no link.
///
/// # Errors
///
/// [`NodeErrorKind::Motion`]: an angle that is no bounded number.
fn chain<T: SolveScalar>(
    values: &[ReadValue<T>],
    on_lines: bool,
) -> Result<Option<RigidMotion<T>>, NodeErrorKind> {
    let motion = NodeErrorKind::Motion;
    let mut turned: Option<RigidMotion<T>> = None;
    for v in values {
        let spin = match v.coord {
            Coord::Spin(Some(axis)) => {
                RigidMotion::rotation_by(axis.unit(), v.angle()).map_err(motion)?
            }
            Coord::SpinAbout(_) => {
                let Some(line) = v.line else {
                    unreachable!("a spin about a read axis is evaluated with its line")
                };
                let turn = RigidMotion::rotation_by(line.dir(), v.angle()).map_err(motion)?;
                if on_lines {
                    let foot = line.foot() - Point3::origin();
                    RigidMotion::translation(foot)
                        .and_then(|into| into.compose(turn))
                        .and_then(|turned| {
                            turned.compose(RigidMotion::translation(Vec3::zero() - foot)?)
                        })
                        .map_err(motion)?
                } else {
                    turn
                }
            }
            Coord::Spin(None) | Coord::Slide(_) | Coord::SlideAlong(_) => continue,
        };
        turned = Some(match turned {
            Some(inner) => spin.compose(inner).map_err(motion)?,
            None => spin,
        });
    }
    Ok(turned)
}

/// **A bundle with no mate placed by its values** (D10
/// `[placement.values]`): the chain of spins ([`chain`]), each turning
/// the copy about its own origin or about the line it reads, then the
/// sum of the slides, each its value along its direction: a target
/// space's axis or a direction read off a body, so on the target's own
/// axes the copy's origin is its slides. Composed as motions. The bundle
/// rule has admitted the values as the six freedoms, each once; where a
/// slide reads a direction, the three are admitted where they are
/// independent, decided here over the session box ([`independent`]) in
/// `band`.
///
/// # Errors
///
/// [`MateFault::NoChart`] ([`NoChartWhy::ReadSlidesDoNotSpan`]) for
/// slides along read directions that are not independent;
/// [`NodeErrorKind::Motion`]: an angle or a translation that is no
/// bounded number.
pub(crate) fn unmated_motion<T: SolveScalar>(
    values: &[ReadValue<T>],
    band: Option<Band>,
) -> Result<RigidMotion<T>, NodeErrorKind> {
    let mut shift = Vec3::zero();
    let mut heads = Vec::new();
    for v in values {
        match v.coord {
            Coord::Slide(Some(TargetAxis::X)) => shift.x = v.by,
            Coord::Slide(Some(TargetAxis::Y)) => shift.y = v.by,
            Coord::Slide(Some(TargetAxis::Z)) => shift.z = v.by,
            Coord::Slide(None) => {
                unreachable!("the bundle rule admits no mated slide with no mate")
            }
            Coord::SlideAlong(_) | Coord::Spin(_) | Coord::SpinAbout(_) => {}
        }
        if v.coord.is_slide() {
            heads.push(match (v.coord, v.line) {
                (Coord::SlideAlong(_), Some(line)) => Heading {
                    dir: line.dir().get(),
                    frame: false,
                },
                (Coord::Slide(Some(axis)), _) => Heading {
                    dir: axis.unit().get(),
                    frame: true,
                },
                _ => unreachable!("a slide along a read direction is evaluated with its line"),
            });
        }
    }
    let reads: Vec<&ReadValue<T>> = values
        .iter()
        .filter(|v| matches!(v.coord, Coord::SlideAlong(_)))
        .collect();
    if let Some(first) = reads.first() {
        let Some(band) = band else {
            unreachable!("a bundle reading a direction is folded with its band")
        };
        if !independent(&heads, Vec3::unit_z(), band) {
            return Err(NodeErrorKind::Mate(Box::new(MateFault::NoChart {
                value: first.value,
                why: NoChartWhy::ReadSlidesDoNotSpan,
            })));
        }
        for v in reads {
            if let Some(line) = v.line {
                shift = shift + line.dir().get() * v.by;
            }
        }
    }
    let slid = RigidMotion::translation(shift).map_err(NodeErrorKind::Motion)?;
    match chain(values, true)? {
        Some(turned) => slid.compose(turned).map_err(NodeErrorKind::Motion),
        None => Ok(slid),
    }
}

/// **A lone point mate's copy placed by its chain** (D10
/// `[placement.values]`): the copy's mated point `on` carried onto the
/// target's `to`, turned about it by the chain of spins in the order
/// written ([`chain`]), a read axis's turn about its direction through
/// the mated point, so a chain of zeros leaves the copy's own axes the
/// target space's. Composed as motions.
///
/// # Errors
///
/// [`NodeErrorKind::Motion`]: an angle or a point that is no bounded
/// number.
pub(crate) fn point_motion<T: SolveScalar>(
    on: Point3<T>,
    to: Point3<T>,
    values: &[ReadValue<T>],
) -> Result<RigidMotion<T>, NodeErrorKind> {
    let motion = |e| NodeErrorKind::Motion(e);
    let into = RigidMotion::translation(to - Point3::origin()).map_err(motion)?;
    let out = RigidMotion::translation(Point3::origin() - on).map_err(motion)?;
    let turned = match chain(values, false)? {
        Some(turned) => into.compose(turned).map_err(motion)?,
        None => into,
    };
    turned.compose(out).map_err(motion)
}

/// **A folded bundle's copy placed at its values**: the relative pose
/// with each value's freedom set, inside what the mates leave, on the
/// chart of the one mate fixing a direction. The bundle rule has
/// admitted every value's freedom (`super::solve::overconstrained`) and
/// as many slides as the mates leave translations, so each is held by
/// the residual by construction: a spin turns about the residual's own
/// line, or about the target's own direction through the copy's origin
/// where every line along it will do.
///
/// **The slides.** The copy stands where the mate and the spin seat it,
/// its translation's part in what the mate leaves taken off, plus each
/// slide's value along its direction there ([`Chart::slide_direction`]):
/// `t' = t − p + Σ u_i v_i`, `p` the part of `t` in what the mate leaves:
/// `Σ u_i (u_i · t)` along one direction or the chart's own orthonormal
/// axes, the mate's projection ([`Chart::part_left`]) along any other
/// set. Nothing is solved.
///
/// # Errors
///
/// [`MateFault::NoChart`] where the written slides do not span what the
/// mate leaves ([`Chart::span`]), or a read direction does not lie in it.
pub(crate) fn settle<T: SolveScalar, A: ValueAt>(
    coset: Coset<T>,
    values: &[ReadValue<T, A>],
    chart: Option<Chart<T>>,
) -> Result<RigidMotion<T>, NodeErrorKind> {
    let motion = NodeErrorKind::Motion;
    let mut m = coset.representative;
    let mut left = coset.subgroup;
    if values.is_empty() {
        return Ok(m);
    }
    let Some(chart) = chart else {
        unreachable!("the bundle rule admits a value here beside a mate fixing a direction alone")
    };
    // One order whatever order the values are listed in: the spin, then
    // slides along x, y and z, along the mated direction, along read
    // directions, then by address.
    let mut ordered: Vec<&ReadValue<T, A>> = values.iter().collect();
    ordered.sort_by_key(|v| {
        let rank = match v.coord {
            Coord::Spin(_) | Coord::SpinAbout(_) => 0,
            Coord::Slide(Some(a)) => 1 + a.index(),
            Coord::Slide(None) => 4,
            Coord::SlideAlong(_) => 5,
        };
        (rank, v.value)
    });
    let (spins, slides): (Vec<_>, Vec<_>) = ordered.into_iter().partition(|v| !v.coord.is_slide());
    // The rule admits the axisless spin alone here, held loud: the chart
    // turns about the target's own direction.
    assert!(
        spins
            .iter()
            .all(|v: &&ReadValue<T, A>| v.coord == Coord::SPIN),
        "a mate's chart is spun about the target's own direction alone"
    );
    // The slides' directions in what the mate leaves
    // ([`Chart::slide_direction`]) are each a function of the source's
    // geometry and the line it reads alone, so their span is decided
    // here, once, before the spin moves the copy, by the verdict the
    // read-back reads them by ([`Chart::span`]).
    let refuse = |value: A, why: NoChartWhy| value.no_chart(why);
    let heads = slides
        .iter()
        .map(|v| {
            chart
                .slide_direction(&v.coord, v.line.map(|line| (line, v.by)))
                .map_err(|why| refuse(v.value, why))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if chart
        .span(slides.iter().map(|v| &v.coord), &heads)
        .is_none()
    {
        let why = if slides
            .iter()
            .any(|v| matches!(v.coord, Coord::SlideAlong(_)))
        {
            NoChartWhy::ReadSlidesDoNotSpan
        } else {
            NoChartWhy::SlidesDoNotSpan {
                along: chart.aligned.map(TargetAxis::of_index),
                write: super::turn::slides_left_along(slides.len(), chart.n),
            }
        };
        return Err(refuse(slides[0].value, why));
    }
    let spun = spins.clone();
    // The spin first: the slides after it re-measure the copy's origin.
    for v in spins {
        let measured = chart.spin(&m.linear());
        // A turn about the copy's own origin keeps its translation as it
        // is: composed as a turn about that point, a box lane would
        // widen it by the turn's own width levered over the origin's
        // distance, twice.
        let at = residual_turn_point(left).or(chart.line());
        m = if T::spins_by_frames() {
            let turned = chart.turned(v.angle())?;
            let origin = match (chart.seat, at) {
                // The closed form reads the measured spin nowhere, so
                // its width is the turn's alone.
                (Seat::Point { point, copy_point }, _) => {
                    point - turned.linear() * (copy_point - Point3::origin())
                }
                (_, Some(at)) => turned_origin(at, chart.about, v, measured, m.origin())?,
                (_, None) => m.origin(),
            };
            turned.standing_at(origin).map_err(motion)?
        } else {
            match at {
                Some(at) => turn_to(at, chart.about, v, measured)?.compose(m),
                None => turn_to(Point3::origin(), chart.about, v, measured)?
                    .turn_alone()
                    .compose(m.turn_alone())
                    .and_then(|turn| turn.standing_at(m.origin())),
            }
            .map_err(motion)?
        };
        left = after_turn(left).unwrap_or(left);
    }
    // On a frame lane, where `n` is a target axis and the slides run
    // along carried axes, the translation is set from the chart, as the
    // turn is: its component along each slide's axis is the value, and
    // along each axis the mate fixes it is the mate's closed form
    // ([`Chart::seated`]), so no difference of the translation with
    // itself widens it. The span verdict admits such slides only as the
    // axes the mate leaves, so between them they are all three.
    if T::spins_by_frames()
        && !slides.is_empty()
        && chart.aligned.is_some()
        && let Some(run) = slides
            .iter()
            .map(|v| chart.frame_slide(&v.coord, v.by))
            .collect::<Option<Vec<_>>>()
    {
        let shift = (0..3).fold(Vec3::zero(), |t, a| {
            let (along, by) = run
                .iter()
                .find(|&&(w, _, _)| w == a)
                .map(|&(_, along, by)| (along, by))
                .or_else(|| chart.seated(&m.linear(), a))
                .unwrap_or_else(|| {
                    unreachable!("each axis of the frame is slid along or fixed by the mate")
                });
            t + along * by
        });
        // A copy turned by the spin is composed as the motion it is:
        // the shift, then the spin, then the constant turn.
        if let [spin] = spun.as_slice()
            && let Some(head) = chart.head_at(spin.angle(), shift)
        {
            return head.compose(chart.least()).map_err(motion);
        }
        return m
            .standing_at(Point3::new(shift.x, shift.y, shift.z))
            .map_err(motion);
    }
    if slides.is_empty() {
        return Ok(m);
    }
    // The copy stands where the mate seats it plus the sum of its slides:
    // its translation's part in what the mate leaves taken off, and each
    // value along its direction added. Along one direction, or along one
    // orthonormal frame's axes, that part is the dot products along them;
    // along any other set it is the mate's own projection, so nothing
    // divides by the directions' Gram determinant.
    // The bundle rule admits as many slides as the mate leaves
    // translations, so their directions span what it leaves and the sum
    // stands where the mate's seat and their coordinates put the copy.
    assert_eq!(
        heads.len(),
        chart.left(),
        "a settle's slides are as many as the translations its mate leaves"
    );
    let t = m.origin() - Point3::origin();
    let shift = if by_dots(&heads) {
        heads
            .iter()
            .zip(&slides)
            .fold(Vec3::zero(), |s, (h, v)| s + h.dir * (v.by - h.dir.dot(t)))
    } else {
        heads
            .iter()
            .zip(&slides)
            .fold(Vec3::zero(), |s, (h, v)| s + h.dir * v.by)
            - chart.part_left(t)
    };
    // The translation composed onto the copy as a motion: the product the
    // slides have always been placed by, identity part and all.
    RigidMotion::translation(shift)
        .and_then(|slid| slid.compose(m))
        .map_err(motion)
}

/// **A flag mate's one slide**: where the mate seats the copy, and the
/// line it leaves the copy to slide along. The mate fixes every turn, so
/// it has no [`Chart`].
///
/// Each flag's frame stands on its line's foot, the line's point nearest
/// its space's origin ([`crate::pose::FlagLine`]), and the seat carries
/// one frame onto the other. So the seated copy's origin has no part
/// along the line, and the slide's value is the copy's origin measured
/// from the target space's along it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FlagSlide<T: geom_core::Real> {
    /// The seat: the copy's flag's frame carried onto the target's.
    seat: RigidMotion<T>,
    /// The target's own line's direction, every flip along its definition
    /// undone ([`crate::pose::FlagLine::own_line`]).
    line: UnitVec3<T>,
}

impl<T: geom_core::Real> FlagSlide<T> {
    /// The slide of a mate the fold seats at `seat`, `to` its target's
    /// flag, turned over an odd number of times where `against`.
    pub(crate) fn new(seat: RigidMotion<T>, to: &crate::pose::FlagLine<T>, against: bool) -> Self {
        Self {
            seat,
            line: to.own_line(against),
        }
    }

    /// The copy in its seat's turn, its origin at `at`.
    fn stood(&self, at: Point3<T>) -> Result<RigidMotion<T>, NodeErrorKind> {
        self.seat.standing_at(at).map_err(NodeErrorKind::Motion)
    }

    /// How far along `line` the point `p` stands from the target space's
    /// origin: of the copy's origin, the slide's value.
    fn number(line: UnitVec3<T>, p: Point3<T>) -> T {
        (p - Point3::origin()).dot(line.get())
    }

    /// **The copy seated with the point of its line nearest `stood` at
    /// that point's foot on the target's line**: where a gesture puts it.
    pub(crate) fn seated_by(&self, stood: Point3<T>) -> Result<RigidMotion<T>, NodeErrorKind> {
        let by = Self::number(self.line, stood);
        self.stood(self.seat.origin() + self.line.get() * by)
    }
}

impl<T: SolveScalar> FlagSlide<T> {
    /// **The copy at its value**: slid along the target's line, or for a
    /// slide along a read direction, along that direction's part on it.
    ///
    /// # Errors
    ///
    /// [`MateFault::NoChart`] where a read direction does not run along
    /// the line ([`NoChartWhy::ReadSlidesDoNotSpan`]).
    pub(crate) fn settle(
        &self,
        values: &[ReadValue<T>],
        band: Option<Band>,
    ) -> Result<RigidMotion<T>, NodeErrorKind> {
        let [slide] = values else {
            unreachable!("the bundle rule pins a flag mate's copy by one slide")
        };
        let run = match (slide.line, band) {
            (Some(read), Some(band)) => {
                let (line, u) = (self.line.get(), read.dir().get());
                within_what_is_left(off_a_line(line, u, slide.by), band)
                    .and_then(|()| {
                        UnitVec3::new(line * line.dot(u), topo::PoseQueryRead::UnitNorm, band)
                            .map_err(|_| NoChartWhy::ReadSlidesDoNotSpan)
                    })
                    .map_err(|why| slide.value.no_chart(why))?
            }
            (Some(_), None) => unreachable!("a read direction is decided in the fold's band"),
            (None, _) => self.line,
        };
        // The seat's origin has no part along the line, and over a box of
        // the target a lane reads that nothing as wide as the box. Along
        // an axis of the space it is left out, so the copy stands at its
        // slide there.
        let read = self.seat.origin() - Point3::origin() + run.get() * slide.by;
        let stood = super::solve::on_an_axis(run.get()).map_or(read, |axis| {
            let (t, a) = (self.seat.origin(), axis.get());
            let part = |t: T, a: T| if a.exactly_zero() { t } else { a * slide.by };
            let exact = Vec3::new(part(t.x, a.x), part(t.y, a.y), part(t.z, a.z));
            super::solve::read_exactly(exact, || read)
        });
        self.stood(Point3::origin() + stood)
    }
}

/// How far a slide by `by` along `u` stands off the line along `d`:
/// `|by|·|d × u|`, signed as `by` is, only its size held.
fn off_a_line<T: SolveScalar>(d: Vec3<T>, u: Vec3<T>, by: T) -> T {
    by * d.cross(u).norm()
}

/// **A read slide's stand-off, held in the band**: how far its written
/// value would leave the copy off what the mate holds, a length, the
/// reading itself.
///
/// # Errors
///
/// [`NoChartWhy::ReadSlidesDoNotSpan`] where it is not within the band.
fn within_what_is_left<T: SolveScalar>(stand_off: T, band: Band) -> Result<(), NoChartWhy> {
    let within = geom_core::k_stats::decide(MateRead::ReadSlideWithin, Margin::of(stand_off), band);
    match within {
        Ok(Sign::Zero) => Ok(()),
        _ => Err(NoChartWhy::ReadSlidesDoNotSpan),
    }
}

/// **The two target axes a face's chart slides along under `orient`**
/// ([`crate::pose::PoseDef::FaceChart`]): those the plane mate leaves
/// across where the orientation puts the copy's `z`, in `x`, `y`, `z`
/// order, as a sketch's plane placement writes them.
#[must_use]
pub fn face_chart_slides(orient: Orientation) -> [TargetAxis; 2] {
    let along = super::turn::slides_left_along(
        crate::SubgroupFamily::Planar.slides(),
        orient.apply(Vec3::<f64>::unit_z()),
    );
    let mut axes = along.axes();
    match (axes.next(), axes.next(), axes.next()) {
        (Some(a), Some(b), None) => [a, b],
        _ => unreachable!("a plane mate leaves two slides across a target axis"),
    }
}

/// **A face's chart, undecided** ([`crate::pose::PoseDef::FaceChart`];
/// D10 `[placement]`): what the motion a plane placement onto `to`, the
/// face's plane in its space, places its copy at is computed from, under
/// `orient`, its spin (its number and the fraction of a turn it is
/// written as) and its slides (along [`face_chart_slides`]). The copy's
/// mated pose is its own `xy` facing its own `z`, a start cap flipped to
/// look up its `z` as DM1's placement mates one, so the frame's `z` is
/// the face's outward normal.
///
/// It decides nothing alone: what stands in it is carried over its own
/// reach, as a placement's copy is. The first carriage mints its motion
/// ([`Self::mint`]); every later one decides its verdict alone
/// ([`MintedChart::carries`]).
#[derive(Debug, Clone)]
pub(crate) struct FaceChart<T: geom_core::Real> {
    to: PoseValue<T>,
    orient: Orientation,
    spin: (T, Option<crate::expr::Ratio>),
    slides: [T; 2],
}

/// **A face's chart, minted at its first carriage**: its inputs and the
/// one motion they place a copy at. No later carriage mints another.
#[derive(Debug, Clone)]
pub(crate) struct MintedChart<T: geom_core::Real> {
    chart: FaceChart<T>,
    motion: std::sync::Arc<RigidMotion<T>>,
}

impl<T: SolveScalar> FaceChart<T> {
    /// The chart onto `to` under `orient`, `spin` and `slides`.
    pub(crate) fn new(
        to: PoseValue<T>,
        orient: Orientation,
        spin: (T, Option<crate::expr::Ratio>),
        slides: [T; 2],
    ) -> Self {
        Self {
            to: super::solve::tightened(to),
            orient,
            spin,
            slides,
        }
    }

    /// The copy's mated plane, its own `xy`.
    fn on() -> PoseValue<T> {
        PoseValue::Plane {
            normal: UnitVec3::exact_z(),
            offset: T::zero(),
        }
    }

    /// The chart's values, as a placement's fold reads its own.
    fn values(&self) -> [ReadValue<T, FaceValue>; 3] {
        let [a, b] = face_chart_slides(self.orient);
        let value = |value, coord, by, turns| ReadValue {
            value,
            coord,
            by,
            turns,
            line: None,
        };
        [
            value(FaceValue::Spin, Coord::SPIN, self.spin.0, self.spin.1),
            value(FaceValue::Slide(a), Coord::slide(a), self.slides[0], None),
            value(FaceValue::Slide(b), Coord::slide(b), self.slides[1], None),
        ]
    }

    /// **The chart, decided over what reaches `reach`** from its origin:
    /// the placement's arm ([`super::solve::arm_of`], over `reach`, the
    /// slides and the face's distance from the origin) and its chart
    /// ([`Chart::read`]), whose least turn's pole verdict and conditioning
    /// are every decision the chart's arm enters.
    ///
    /// `None` where the arm decides nothing over `band`: what the chart
    /// carries reaches nowhere past its origin (an empty profile on a face
    /// through the space's origin), so no turn of it moves anything and
    /// there is no verdict to lever, as [`DatumChart::decided`] has none.
    fn decided(
        &self,
        reach: Result<Reached, super::LeverRefusal>,
        band: Band,
        tol: geom_core::Tol,
    ) -> Result<Option<Chart<T>>, NodeErrorKind> {
        use crate::pose::PoseConstruction;
        let refuse = |construction| NodeErrorKind::PoseDegenerate { construction };
        let unleverable = |refusal| {
            refuse(PoseConstruction::FaceChartUnleverable {
                refusal: Box::new(refusal),
            })
        };
        let on = Self::on();
        let arm = super::solve::arm_of(
            reach.map_err(unleverable)?,
            [(&on, &self.to)],
            &self.values(),
        )
        .map_err(unleverable)?;
        if arm.decides_over(band).is_err() {
            return Ok(None);
        }
        match Chart::read(&on, &self.to, false, self.orient, arm, band, tol) {
            Ok(Some(chart)) => Ok(Some(chart)),
            Ok(None) => unreachable!("a plane mate fixes a direction"),
            Err(ChartFault::Backwards { write }) => {
                Err(refuse(PoseConstruction::FaceChartBackwards {
                    orient: self.orient,
                    write,
                }))
            }
            Err(ChartFault::Unleverable(refusal)) => Err(unleverable(*refusal)),
            Err(ChartFault::Kind(kind)) => Err(*kind),
        }
    }

    /// **The chart's motion, selected before what it carries exists**: a
    /// trace reads its faces through the turn before the profile's loops
    /// resolve, so the turn is a selection (the geom-core README, "Float
    /// rounding"): its pole verdict alone ([`Chart::selected`]), over the
    /// session box's reach about the frame's origin through the
    /// placement's arm ([`super::solve::arm_of`]), and its conditioning
    /// left to the carriages that consume it ([`MintedChart::carries`]).
    /// The origin stands `|o| = √(offset² + |s|²)` from the space's (the
    /// face's plane's foot, and the slides across it), which needs no
    /// turn. The same motion [`Self::mint`] makes, every bit.
    ///
    /// # Errors
    ///
    /// As [`Self::mint`], less the conditioning's.
    pub(crate) fn select(self, band: Band) -> Result<MintedChart<T>, NodeErrorKind> {
        use crate::pose::PoseConstruction;
        let refuse = |construction| NodeErrorKind::PoseDegenerate { construction };
        let unleverable = |refusal| {
            refuse(PoseConstruction::FaceChartUnleverable {
                refusal: Box::new(refusal),
            })
        };
        let on = Self::on();
        let reach = selection_reach(&self.to, self.slides);
        let arm =
            super::solve::arm_of(reach, [(&on, &self.to)], &self.values()).map_err(unleverable)?;
        let chart = match Chart::selected(
            &on,
            &self.to,
            self.orient,
            arm,
            band,
            MateRead::FaceSelectionPole,
        ) {
            Ok(Some(chart)) => chart,
            Ok(None) => unreachable!("a plane mate fixes a direction"),
            Err(ChartFault::Backwards { write }) => {
                return Err(refuse(PoseConstruction::FaceChartBackwards {
                    orient: self.orient,
                    write,
                }));
            }
            Err(ChartFault::Unleverable(refusal)) => return Err(unleverable(*refusal)),
            Err(ChartFault::Kind(kind)) => return Err(*kind),
        };
        self.settled(chart)
    }

    /// The coset and the values settled on `chart`, the motion.
    fn settled(self, chart: Chart<T>) -> Result<MintedChart<T>, NodeErrorKind> {
        let on = Self::on();
        let Some(coset) =
            super::solve::fold_cosets([(&on, &self.to)]).map_err(NodeErrorKind::Motion)?
        else {
            unreachable!("one mate meets the unconstrained coset")
        };
        let motion = settle(coset, &self.values(), Some(chart))?;
        Ok(MintedChart {
            chart: self,
            motion: std::sync::Arc::new(motion),
        })
    }

    /// **The chart's motion, minted at its first carriage**, of what
    /// reaches `reach`: decided as [`MintedChart::carries`] decides, then the
    /// mate's coset ([`super::solve::fold_cosets`]) and the values settled
    /// on it ([`settle`]), the calls a placement's fold makes.
    ///
    /// # Errors
    ///
    /// [`crate::pose::PoseConstruction::FaceChartBackwards`] within the
    /// band about the least turn's pole, naming the orientation to write;
    /// [`crate::pose::PoseConstruction::FaceChartUnleverable`] for what
    /// it carries reaching no finite bound, an arm past the format's
    /// reach, or a lever past the run's rounding reach under every
    /// orientation; a direction the band cannot mint; a motion's
    /// overflow.
    pub(crate) fn mint(
        self,
        reach: Result<Reached, super::LeverRefusal>,
        band: Band,
        tol: geom_core::Tol,
    ) -> Result<MintedChart<T>, NodeErrorKind> {
        match self.decided(reach, band, tol)? {
            Some(chart) => self.settled(chart),
            // Nothing carried to decide over: the turn is the selection's.
            None => self.select(band),
        }
    }
}

impl<T: geom_core::Real> MintedChart<T> {
    /// The motion its first carriage minted.
    pub(crate) fn motion(&self) -> &std::sync::Arc<RigidMotion<T>> {
        &self.motion
    }
}

impl<T: SolveScalar> MintedChart<T> {
    /// **Whether the chart carries what reaches `reach`** from its origin:
    /// its verdict over that reach alone. The settle reads nothing a
    /// carriage holds (a slide's verdicts are the placement's, over the
    /// session box), so the chart's own decisions are all a carriage
    /// owes.
    ///
    /// # Errors
    ///
    /// As [`FaceChart::mint`], less a motion's.
    pub(crate) fn carries(
        &self,
        reach: Result<Reached, super::LeverRefusal>,
        band: Band,
        tol: geom_core::Tol,
    ) -> Result<(), NodeErrorKind> {
        self.chart.decided(reach, band, tol).map(drop)
    }
}

/// **The reach a turn selected before what it carries exists is decided
/// over** (the geom-core README, "Float rounding"): the session box's
/// about its space's origin, carried past the frame's origin, which
/// stands `|o| = √(f² + |s|²)` from the space's, `f` the mated pose's
/// foot and `s` the slides across it. A face's chart and a datum mint
/// their turns over it alike.
pub(crate) fn selection_reach<T: SolveScalar>(
    to: &PoseValue<T>,
    slides: impl IntoIterator<Item = T>,
) -> Reached {
    let foot = super::solve::pose_origin(to) - Point3::origin();
    let origin = slides
        .into_iter()
        .fold(foot.norm_squared(), |sum, s| sum + s.powi(2))
        .sqrt();
    Reached::of(origin).map(geom_core::tolerance::session_box_reach_from)
}

/// **A datum's chart, undecided** (D10 `[placement.datums]`): the mate
/// of its bundle fixing a direction, read as its fold read it, and the
/// values its arm is formed over. The datum mints its turn deciding its
/// pole over the session box alone ([`Chart::selected_of`]); each reader
/// decides it over the points it uses the turn at ([`Self::decided`]).
#[derive(Debug, Clone)]
pub(crate) struct DatumChart<T: geom_core::Real> {
    mate: MateRef,
    on: PoseValue<T>,
    to: PoseValue<T>,
    against: bool,
    orient: Orientation,
    values: Vec<ReadValue<T>>,
}

impl<T: SolveScalar> DatumChart<T> {
    /// The chart of `mate`, equating `on` with `to` under `orient`, its
    /// arm formed over `values`.
    pub(crate) fn new(
        mate: MateRef,
        (on, to): (PoseValue<T>, PoseValue<T>),
        against: bool,
        orient: Orientation,
        values: Vec<ReadValue<T>>,
    ) -> Self {
        Self {
            mate,
            on,
            to,
            against,
            orient,
            values,
        }
    }

    /// **The chart decided over what reaches `reach`** from the datum's
    /// origin, its arm taken `times` over: the placement's arm
    /// ([`super::solve::arm_of`]) and its chart ([`Chart::of`]), as a
    /// placement's fold decides its own. A reader whose image moves by
    /// twice its offset (a reflection, a spin about a line the turn
    /// carries) levers the turn twice. Over an arm no longer than the
    /// band's zero the turn moves no point a reader uses past it,
    /// whatever it rounds to, so there is nothing to decide
    /// ([`Arm::decides_over`]).
    ///
    /// # Errors
    ///
    /// [`MateFault::Backwards`] naming the datum's mate within the band
    /// about the least turn's pole; [`MateFault::Unleverable`] for a
    /// reader with no reach, an arm past the format's reach, or a lever
    /// past the run's rounding reach under every orientation; a direction
    /// the band cannot mint.
    fn decided(
        &self,
        reach: Result<Reached, super::LeverRefusal>,
        times: f64,
        band: Band,
        tol: geom_core::Tol,
    ) -> Result<(), NodeErrorKind> {
        let unleverable = |refusal| {
            NodeErrorKind::Mate(Box::new(MateFault::Unleverable {
                mate: self.mate,
                refusal: Box::new(refusal),
            }))
        };
        let once = super::solve::arm_of(
            reach.map_err(unleverable)?,
            [(&self.on, &self.to)],
            &self.values,
        )
        .map_err(unleverable)?;
        let arm = once.times(times).map_err(unleverable)?;
        if arm.decides_over(band).is_err() {
            return Ok(());
        }
        Chart::of(
            self.mate,
            &self.on,
            &self.to,
            self.against,
            self.orient,
            arm,
            band,
            tol,
        )
        .map(drop)
    }
}

/// **A datum's chart as a reader holds it**: the chart, and where the
/// reader uses its turn. `at` is a reach about the datum's origin a read
/// fixed (a read of the datum's own `z` axis, `xy` plane or origin
/// uses its own turn there); `None` leaves it to the reader's own
/// points, measured about `origin`, the datum's origin in the reader's
/// coordinates. `times` is how many times over the reader levers the
/// turn ([`DatumChart::decided`]).
#[derive(Debug, Clone)]
pub(crate) struct Pending<T: geom_core::Real> {
    chart: std::sync::Arc<DatumChart<T>>,
    at: Option<Reached>,
    origin: Point3<T>,
    times: f64,
}

impl<T: SolveScalar> Pending<T> {
    /// **Whether the reader carries what reaches `reach(o)` from `o`**,
    /// the datum's origin in the reader's coordinates: the chart decided
    /// where the reader uses its turn ([`DatumChart::decided`]), which
    /// forms its arm about that origin as a placement's fold forms its
    /// own about its copy's. A read that fixed where the turn is used
    /// measures nothing.
    ///
    /// # Errors
    ///
    /// As [`DatumChart::decided`].
    pub(crate) fn carries(
        &self,
        reach: impl FnOnce(Point3<T>) -> Result<Reached, super::LeverRefusal>,
        band: Band,
        tol: geom_core::Tol,
    ) -> Result<(), NodeErrorKind> {
        let reach = match self.at {
            Some(at) => Ok(at),
            None => reach(self.origin),
        };
        self.chart.decided(reach, self.times, band, tol)
    }

    /// The chart levered twice over: read where a reflection or a spin
    /// about a line it carries moves its image by twice its offset.
    pub(crate) fn doubled(self) -> Self {
        Self {
            times: 2.0 * self.times,
            ..self
        }
    }

    /// The chart read through a copy at `motion`: the datum's origin
    /// where the copy carries it.
    pub(crate) fn moved(self, motion: &RigidMotion<T>) -> Self {
        Self {
            origin: motion.transform_point(self.origin),
            ..self
        }
    }
}

/// **A reach about `at` carried to `o`**, both points of one space: what
/// reaches `reach` from `at` reaches no farther than that past their
/// distance. How a reader that measures about its own point hands a
/// datum's chart its reach about the datum's origin
/// ([`Pending::carries`]).
pub(crate) fn reach_past<T: SolveScalar>(reach: Reached, at: Point3<T>, o: Point3<T>) -> Reached {
    reach + Reached::of((at - o).norm())
}

/// **The charts in `charts`, each once**: of the holdings of one chart
/// read at one origin and lever, the one left to the reader's points
/// and the widest fixed reach, so a chain of datums reading one another
/// more than once holds no more than that.
pub(crate) fn distinct<T: SolveScalar>(charts: Vec<Pending<T>>) -> Vec<Pending<T>> {
    let key = |p: &Pending<T>| {
        let o = p.origin;
        (
            std::sync::Arc::as_ptr(&p.chart) as usize,
            p.times.to_bits(),
            [o.x, o.y, o.z].map(|c| [c.lower(), c.upper()].map(f64::to_bits)),
            p.at.is_none(),
        )
    };
    let mut out: Vec<Pending<T>> = Vec::with_capacity(charts.len());
    for p in charts {
        match out.iter_mut().find(|held| key(held) == key(&p)) {
            Some(held) => {
                if let (Some(a), Some(b)) = (held.at, p.at) {
                    held.at = Some(a.max(b));
                }
            }
            None => out.push(p),
        }
    }
    out
}

/// **A datum's value** (D10 `[placement.datums]`): its frame, in its
/// target's coordinates, and its charts left undecided beside it, its
/// own and those of the datums it reads, for its readers to decide
/// ([`Self::read`]). A datum decides nothing alone.
#[derive(Debug, Clone)]
pub struct DatumFrame<T: geom_core::Real> {
    frame: RigidMotion<T>,
    own: Option<std::sync::Arc<DatumChart<T>>>,
    passed: std::sync::Arc<[Pending<T>]>,
}

impl<T: geom_core::Real> DatumFrame<T> {
    /// The frame: its target's axes moved by the motion its bundle
    /// solved to.
    pub fn frame(&self) -> &RigidMotion<T> {
        &self.frame
    }
}

impl<T: SolveScalar> DatumFrame<T> {
    /// The datum's `frame`, its `own` chart, and the charts its reads
    /// pass on to it.
    pub(crate) fn new(
        frame: RigidMotion<T>,
        own: Option<DatumChart<T>>,
        passed: Vec<Pending<T>>,
    ) -> Self {
        Self {
            frame,
            own: own.map(std::sync::Arc::new),
            passed: distinct(passed).into(),
        }
    }

    /// **The charts a read of the datum holds**. Its own turn lands its
    /// `z` on the mated direction to within rounding and leaves its roll
    /// loose, so a read of its `z` axis, `xy` plane or origin
    /// (`at_origin`) uses its own turn at its origin alone, and any
    /// other read at the reader's own points. A chart it passes on is
    /// held as it came: its `z` may be another datum's rolled axis, so
    /// no read of this one fixes where that turn is used.
    pub(crate) fn read(&self, at_origin: bool) -> Vec<Pending<T>> {
        let own = self.own.iter().map(|chart| Pending {
            chart: std::sync::Arc::clone(chart),
            at: at_origin.then_some(Reached::NOWHERE),
            origin: self.frame.origin(),
            times: 1.0,
        });
        own.chain(self.passed.iter().cloned()).collect()
    }
}

/// **The turn about the line through `at` along `d` that takes a copy
/// spun `measured` to `v`'s spin**: by the difference of the two, or,
/// for a spin written as a fraction of a turn, the measured spin undone
/// and then the written turn made, each from its own sine and cosine,
/// so the written one is exact where its form is.
fn turn_to<T: SolveScalar, A>(
    at: Point3<T>,
    d: UnitVec3<T>,
    v: &ReadValue<T, A>,
    measured: T,
) -> Result<RigidMotion<T>, NodeErrorKind> {
    match v.turns {
        Some(_) => RigidMotion::rotation_about_axis_by(at, d, v.angle()).and_then(|written| {
            written.compose(RigidMotion::rotation_about_axis_by(
                at,
                d,
                Angle::radians(-measured),
            )?)
        }),
        None => RigidMotion::rotation_about_normalized_axis(at, d.get(), v.by - measured),
    }
    .map_err(NodeErrorKind::Motion)
}

/// **Where [`turn_to`] takes the point `o`.** Beside a spin written as a
/// fraction of a turn, a measured spin that is exactly zero has nothing
/// to undo, so `o` is turned by the written spin alone, moving first as
/// undoing the measured one moves it.
fn turned_origin<T: SolveScalar, A>(
    at: Point3<T>,
    d: UnitVec3<T>,
    v: &ReadValue<T, A>,
    measured: T,
    o: Point3<T>,
) -> Result<Point3<T>, NodeErrorKind> {
    if v.turns.is_some() && measured.exactly_zero() {
        let from = Vec3::new(o.x, o.y, o.z);
        let undone = super::solve::read_exactly(from, || from - d.get().cross(o - at) * measured);
        return Ok(RigidMotion::rotation_about_axis_by(at, d, v.angle())
            .map_err(NodeErrorKind::Motion)?
            .transform_point(Point3::new(undone.x, undone.y, undone.z)));
    }
    Ok(turn_to(at, d, v, measured)?.transform_point(o))
}

/// **The line a residual's turns about its direction fix**: the
/// residual's own for a line's or a ball's group, none for a group
/// freeing every translation across its direction.
fn residual_turn_point<T: geom_core::Real>(g: Subgroup<T>) -> Option<Point3<T>> {
    match g {
        Subgroup::Cylindrical { point, .. }
        | Subgroup::Revolute { point, .. }
        | Subgroup::Spherical { point } => Some(point),
        Subgroup::Se3
        | Subgroup::Planar { .. }
        | Subgroup::Parallel { .. }
        | Subgroup::Prismatic { .. }
        | Subgroup::Translation
        | Subgroup::PlaneTranslation { .. }
        | Subgroup::Trivial => None,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::{
        Chart, Charted, Coord, Mint, ReadValue, RigidMotion, Seat, heading_of, read_back, settle,
    };
    use crate::mate::coset::{Coset, Subgroup};
    use crate::mate::{MateRef, MateSense, Orientation, TargetAxis};
    use crate::node::{ConstraintId, RecipeNodeId};
    use crate::pose::PoseValue;
    use geom_core::linalg::{Affine3, Point3, UnitVec3, Vec3};
    use geom_core::predicate::Band;

    /// **A turn refused at its pole asks whether any orientation clears
    /// its conditioning**: `−z` written onto `+z` under the identity, an
    /// exact pole, over a lever of twice the run's rounding reach, refuses
    /// as the lever ([`super::ChartRefusal::Lever`]), since even the
    /// orientation nearest (a chord of 2) levers the turn past the reach;
    /// over a quarter of the reach it is the pole band's. At every `ε`.
    #[test]
    fn an_exact_pole_past_the_rounding_reach_refuses_as_its_lever() {
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).expect("a band");
        let reach = tol.rounding_reach().get();
        let chart = |lever: f64| {
            Chart::charted(
                UnitVec3::exact_z(),
                -UnitVec3::exact_z(),
                Seat::Depth(0.0),
                false,
                Orientation::IDENTITY,
                geom_core::test_support::fixture_lever(lever),
                band,
                Mint::Decided(tol),
            )
        };
        let past = chart(2.0 * reach);
        assert!(
            matches!(&past, Err(super::ChartRefusal::Lever(r))
                if matches!(**r, crate::mate::LeverRefusal::PastRoundingReach { .. })),
            "a lever of 2R at the pole refuses as the lever: {past:?}"
        );
        let short = chart(reach / 4.0);
        assert!(
            matches!(short, Err(super::ChartRefusal::Pole)),
            "a lever of R/4 at the pole is the band's: {short:?}"
        );
    }

    /// **A selected face chart's pole band is levered at the session
    /// box's reach about the frame's origin**: a face 5 m off the origin,
    /// its outward normal tilted `δ` off the frame's `−z`, refuses
    /// backwards where `δ` times the arm is within the band's escalation,
    /// and selects past it. The arm is the box's far corner from the
    /// frame's origin plus the face's own distance, `√3·E + 5 + 5`. At
    /// seven zero-thresholds over that arm the chart refuses, and at
    /// fourteen it selects. Red against the box's reach read at half (the
    /// band then ends near five), and at twice (it reaches past fourteen).
    #[test]
    fn a_selected_charts_pole_band_is_levered_at_the_session_boxs_reach() {
        let band = Band::linear(geom_core::Tol::witness()).expect("a band");
        let offset = 5.0;
        let arm = geom_core::tolerance::session_box_reach_from(offset) + offset;
        let select = |k: f64| {
            let delta = k * band.zero() / arm;
            let normal = UnitVec3::along(Vec3::new(delta.sin(), 0.0, -delta.cos()));
            super::FaceChart::new(
                crate::pose::PoseValue::Plane { normal, offset },
                Orientation::IDENTITY,
                (0.0, None),
                [0.0, 0.0],
            )
            .select(band)
            .map(|_| ())
        };
        assert!(
            matches!(
                select(7.0),
                Err(crate::NodeErrorKind::PoseDegenerate {
                    construction: crate::pose::PoseConstruction::FaceChartBackwards { .. }
                })
            ),
            "within the band about the pole the selection refuses"
        );
        assert!(select(14.0).is_ok(), "past the band it selects");
    }

    /// **On axes that lie in what the mate leaves, the sum of the slides
    /// is the copy's origin measured along them, bit for bit**: a rest on
    /// a plane tilted off every target axis, the copy's face on its own
    /// `z`, spun and slid along both carried axes, settles where the
    /// projection reading `t + Σ c_a (v_a − t·c_a)` puts it — every
    /// bit, since a bundle written on target axes before the sum reading
    /// must stand where it stood. *Breaks if* a carried axis in the plane
    /// is run through the Gram system, whose solve moves the low bits.
    #[test]
    fn the_sum_on_a_tilted_planes_carried_axes_is_the_projection_bit_for_bit() {
        let band = Band::linear(geom_core::Tol::witness()).expect("a band");
        let unit = |v: Vec3<f64>| UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band).unwrap();
        let d = unit(Vec3::new(0.3, -0.2, 0.9));
        let chart = Chart::charted(
            d,
            UnitVec3::exact_z(),
            Seat::Depth(0.25),
            false,
            Orientation::IDENTITY,
            geom_core::Lever::session_box(),
            band,
            Mint::Decided(geom_core::Tol::witness()),
        )
        .expect("a chart off the pole");
        let value = |k: u32, coord, by| ReadValue {
            value: MateRef::new(RecipeNodeId::WORLD, ConstraintId(crate::MintId::new(k, 1))),
            coord,
            by,
            turns: None,
            line: None,
        };
        let values = [
            value(1, Coord::SPIN, 0.7),
            value(2, Coord::slide(TargetAxis::X), 0.031),
            value(3, Coord::slide(TargetAxis::Y), -0.0175),
        ];
        // One admitted pose of the rest: the least turn, its depth along
        // `d` and an in-plane offset.
        let seat = d.get() * 0.25 + chart.carried(0) * 0.4;
        let start = chart
            .least()
            .standing_at(Point3::new(seat.x, seat.y, seat.z))
            .unwrap();
        let coset = Coset {
            subgroup: Subgroup::Planar { normal: d },
            representative: start,
        };
        let at = settle(coset, &values, Some(chart))
            .expect("the bundle settles")
            .to_affine();
        // The spin alone, then the projection reading over its pose.
        let spun = settle(coset, &values[..1], Some(chart)).expect("the spin settles");
        let t = spun.to_affine().translation;
        let shift = [(0, 0.031), (1, -0.0175)]
            .into_iter()
            .fold(Vec3::zero(), |s, (a, v)| {
                s + chart.carried(a) * (v - t.dot(chart.carried(a)))
            });
        let want = RigidMotion::translation(shift)
            .unwrap()
            .compose(spun)
            .unwrap()
            .to_affine();
        let bits = |m: &Affine3<f64>| {
            let l = m.linear;
            [
                m.translation.x,
                m.translation.y,
                m.translation.z,
                l.c0.x,
                l.c0.y,
                l.c0.z,
                l.c1.x,
                l.c1.y,
                l.c1.z,
                l.c2.x,
                l.c2.y,
                l.c2.z,
            ]
            .map(f64::to_bits)
        };
        assert_eq!(
            bits(&at),
            bits(&want),
            "the settled map, {at:?} against {want:?}"
        );
        assert!(
            (t - at.translation).norm() > 1e-3,
            "the slides moved the copy: the row is not vacuous"
        );
    }

    /// **Where the slides' directions are well posed, the sum agrees with
    /// their solve to within the band**: a rest on a plane tilted off every
    /// target axis, seated off its own origin, spun and slid along two
    /// read directions in the plane `α` apart. The settle places it at
    /// the mate's seat plus the sum of the slides; the copy's origin
    /// measured along the two directions by the read-back's solve
    /// ([`super::coordinates`]), then moved to each value, stands within
    /// `ε` of it, at angles whose span the verdict passes at every `ε`. *Breaks if* the sum drops
    /// the seat's part in the plane, or adds a slide's value along a
    /// direction other than its own.
    #[test]
    fn the_sum_of_read_slides_agrees_with_the_dual_solve_where_it_is_posed() {
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).expect("a band");
        let unit = |v: Vec3<f64>| UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band).unwrap();
        let d = unit(Vec3::new(0.3, -0.2, 0.9));
        let chart = Chart::charted(
            d,
            UnitVec3::exact_z(),
            Seat::Depth(0.25),
            false,
            Orientation::IDENTITY,
            geom_core::Lever::session_box(),
            band,
            Mint::Decided(tol),
        )
        .expect("a chart off the pole");
        let seat = d.get() * 0.25 + chart.carried(0) * 0.4 + chart.carried(1) * -0.3;
        let coset = Coset {
            subgroup: Subgroup::Planar { normal: d },
            representative: chart
                .least()
                .standing_at(Point3::new(seat.x, seat.y, seat.z))
                .unwrap(),
        };
        for alpha in [1.0_f64, 3e-1, 1e-1, 3e-2] {
            let u1 = chart.carried(0);
            let u2 = u1 * alpha.cos() + d.get().cross(u1) * alpha.sin();
            let line = |u| Some(crate::pose::AxisLine::through(Point3::origin(), unit(u)));
            let value = |k: u32, coord, by, line| ReadValue {
                value: MateRef::new(RecipeNodeId::WORLD, ConstraintId(crate::MintId::new(k, 1))),
                coord,
                by,
                turns: None,
                line,
            };
            let along = || Coord::SlideAlong(crate::pose::RoleRead::plain(crate::VarId::WORLD));
            let values = [
                value(1, Coord::SPIN, 0.7, None),
                value(2, along(), 0.031, line(u1)),
                value(3, along(), -0.0175, line(u2)),
            ];
            let at = settle(coset, &values, Some(chart))
                .expect("the bundle settles")
                .origin();
            let spun = settle(coset, &values[..1], Some(chart)).expect("the spin settles");
            let t = spun.origin() - Point3::origin();
            let heads: Vec<super::Heading<f64>> = values[1..]
                .iter()
                .map(|v| {
                    chart
                        .slide_direction(&v.coord, v.line.map(|l| (l, v.by)))
                        .unwrap()
                })
                .collect();
            let span = chart
                .span(values[1..].iter().map(|v| &v.coord), &heads)
                .expect("two directions span the plane");
            let w = super::coordinates(&heads, span, d.get(), t);
            let solved = Point3::origin()
                + heads
                    .iter()
                    .zip(&values[1..])
                    .zip(w)
                    .fold(t, |s, ((h, v), w)| s + h.dir * (v.by - w));
            assert!(
                (at - solved).norm() <= tol.eps(),
                "{alpha:e} apart: the sum {at:?}, the solve {solved:?}"
            );
            assert!(
                (at - spun.origin()).norm() > 1e-3,
                "{alpha:e} apart: the slides moved the copy"
            );
        }
    }

    /// **Carried axes beside a copy direction nearly in the target's plane
    /// place the copy at the seat plus the sum of their slides, or refuse
    /// typed**: a rest on the target's `xy` of a copy whose mated
    /// direction is `(1, 1, s)`, seated off the plane's foot, slid
    /// `0.031` along carried `x` and `−0.0175` along carried `y`. Their
    /// parts in the plane close as `s` falls. Wherever the span verdict
    /// passes, the copy stands at its depth, finite, its in-plane seat
    /// taken off and each value added along its own direction; below the
    /// verdict it refuses `SlidesDoNotSpan`. *Breaks if* the settle
    /// solves the slides' Gram system (its error grows as `1/s²` and
    /// overflows past `f64`), keeps the seat's part in the plane, or
    /// runs a value along another slide's direction.
    #[test]
    fn oblique_carried_axes_near_parallel_place_by_the_sum_or_refuse_typed() {
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).expect("a band");
        let unit = |v: Vec3<f64>| UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band).unwrap();
        let d = UnitVec3::exact_z();
        let (a, b) = (0.031, -0.0175);
        let mut landed_at_small_s = false;
        for s in [1e-1_f64, 1e-3, 1e-5, 1e-7, 1e-8] {
            let chart = Chart::charted(
                d,
                unit(Vec3::new(1.0, 1.0, s)),
                Seat::Depth(0.25),
                false,
                Orientation::IDENTITY,
                geom_core::Lever::session_box(),
                band,
                Mint::Decided(tol),
            )
            .expect("a chart off the pole");
            let seat = Vec3::new(0.4, -0.3, 0.25);
            let coset = Coset {
                subgroup: Subgroup::Planar { normal: d },
                representative: chart
                    .least()
                    .standing_at(Point3::new(seat.x, seat.y, seat.z))
                    .unwrap(),
            };
            let value = |k: u32, coord, by| ReadValue {
                value: MateRef::new(RecipeNodeId::WORLD, ConstraintId(crate::MintId::new(k, 1))),
                coord,
                by,
                turns: None,
                line: None,
            };
            let values = [
                value(1, Coord::slide(TargetAxis::X), a),
                value(2, Coord::slide(TargetAxis::Y), b),
            ];
            match settle(coset, &values, Some(chart)) {
                Ok(at) => {
                    let u = |c: &Coord| chart.slide_direction(c, None).unwrap().dir;
                    let want = Vec3::new(0.0, 0.0, 0.25)
                        + u(&values[0].coord) * a
                        + u(&values[1].coord) * b;
                    let got = at.origin() - Point3::origin();
                    assert!(
                        (got - want).norm() <= tol.eps(),
                        "s {s:e}: the copy stands at {got:?}, the sum at {want:?}"
                    );
                    landed_at_small_s |= s <= 1e-7;
                }
                Err(refused) => {
                    assert!(
                        matches!(
                            &refused,
                            crate::NodeErrorKind::Mate(m) if matches!(
                                **m,
                                super::MateFault::NoChart {
                                    why: super::NoChartWhy::SlidesDoNotSpan { .. },
                                    ..
                                }
                            )
                        ),
                        "s {s:e}: refuses typed: {refused:?}"
                    );
                    assert!(
                        s * 0.5 < 2.0 * tol.k() * tol.eps(),
                        "s {s:e}: refuses past the span verdict's edge"
                    );
                }
            }
        }
        if 2.0 * 2.0 * tol.k() * tol.eps() <= 1e-7 {
            assert!(landed_at_small_s, "a copy lands at s 1e-7 or less");
        }
    }

    /// **The read-back of carried axes nearly parallel in the plane lands
    /// where the copy stands**: the rest of
    /// [`oblique_carried_axes_near_parallel_place_by_the_sum_or_refuse_typed`],
    /// placed, then read back through [`super::read_back`] from the two
    /// mated planes. Wherever it answers, replaying the values it reads
    /// (`Σ xₖ·uₖ`) lands within `1e-12` of the copy's part in the plane,
    /// and each value is within `1e-12 / s` of the one written (the
    /// directions' angle is about `s`, the problem's own conditioning).
    /// *Breaks if* the read-back solves the directions' Gram system (about
    /// `4e-3` off at `s = 1e-7`, `-inf` where its determinant rounds to
    /// zero) or by Cramer's rule, whose two numerators round apart and
    /// replay about `u·|t|/s` off.
    #[test]
    fn the_read_back_of_near_parallel_carried_axes_lands_where_the_copy_stands() {
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).expect("a band");
        let unit = |v: Vec3<f64>| UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band).unwrap();
        let d = UnitVec3::exact_z();
        let (a, b) = (0.031, -0.0175);
        let mut read = 0;
        let mut read_at_small_s = false;
        for s in [1e-1_f64, 1e-3, 1e-5, 1e-7, 1e-8] {
            let copy_d = unit(Vec3::new(1.0, 1.0, s));
            let chart = Chart::charted(
                d,
                copy_d,
                Seat::Depth(0.25),
                false,
                Orientation::IDENTITY,
                geom_core::Lever::session_box(),
                band,
                Mint::Decided(tol),
            )
            .expect("a chart off the pole");
            let coset = Coset {
                subgroup: Subgroup::Planar { normal: d },
                representative: chart
                    .least()
                    .standing_at(Point3::new(0.4, -0.3, 0.25))
                    .unwrap(),
            };
            let value = |k: u32, coord, by| ReadValue {
                value: MateRef::new(RecipeNodeId::WORLD, ConstraintId(crate::MintId::new(k, 1))),
                coord,
                by,
                turns: None,
                line: None,
            };
            let values = [
                value(1, Coord::slide(TargetAxis::X), a),
                value(2, Coord::slide(TargetAxis::Y), b),
            ];
            let Ok(at) = settle(coset, &values, Some(chart)) else {
                continue;
            };
            let on = PoseValue::Plane {
                normal: copy_d,
                offset: 0.0,
            };
            let to = PoseValue::Plane {
                normal: d,
                offset: 0.25,
            };
            let charted = Charted {
                on: &on,
                to: &to,
                against: false,
                orient: Orientation::IDENTITY,
            };
            let coords = [values[0].coord, values[1].coord];
            let read_values = read_back(Some(charted), &at.to_affine(), &coords[..], band, tol);
            let [Some(x), Some(y)] = read_values[..] else {
                continue;
            };
            let u = |c: &Coord| chart.slide_direction(c, None).unwrap().dir;
            let t = at.origin() - Point3::origin();
            let replay = u(&coords[0]) * x + u(&coords[1]) * y;
            let part = chart.part_left(t);
            assert!(
                (replay - part).norm() <= 1e-12,
                "s {s:e}: the values {x}, {y} replay to {replay:?}, the copy's part {part:?}"
            );
            for (k, (got, want)) in [x, y].into_iter().zip([a, b]).enumerate() {
                assert!(
                    (got - want).abs() * s <= 1e-12,
                    "s {s:e}: slide {k} reads back {got}, written {want}"
                );
            }
            read += 1;
            read_at_small_s |= s <= 1e-5;
        }
        assert!(
            read >= 2,
            "the read-back answers at s 1e-1 and 1e-3: {read}"
        );
        if 2.0 * 2.0 * tol.k() * tol.eps() <= 1e-5 {
            assert!(read_at_small_s, "the read-back answers at s 1e-5 or less");
        }
    }

    /// **Slides whose span [`Chart::span`] refuses read back
    /// nothing**: carried `x` and `y` beside a copy direction `(1, 1, 0)`
    /// lying in the target's plane `z`, whose parts in the plane are
    /// antiparallel. The chart stands and each slide has its direction,
    /// so the one refusal left is the span's. *Breaks if* the read-back
    /// solves a set the verdict refuses, which divides by a determinant
    /// of rounding alone.
    #[test]
    fn slides_whose_span_is_refused_read_back_nothing() {
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).expect("a band");
        let copy_d = UnitVec3::new(
            Vec3::new(1.0, 1.0, 0.0),
            topo::PoseQueryRead::UnitNorm,
            band,
        )
        .unwrap();
        let d = UnitVec3::exact_z();
        let chart = Chart::charted(
            d,
            copy_d,
            Seat::Depth(0.25),
            false,
            Orientation::IDENTITY,
            geom_core::Lever::session_box(),
            band,
            Mint::Decided(tol),
        )
        .expect("a chart off the pole");
        let coords: [Coord; 2] = [Coord::slide(TargetAxis::X), Coord::slide(TargetAxis::Y)];
        let heads: Vec<_> = coords
            .iter()
            .map(|c| {
                chart
                    .slide_direction(c, None)
                    .expect("each slide has its direction")
            })
            .collect();
        assert!(
            chart.span(&coords, &heads).is_none(),
            "antiparallel parts in the plane do not span it"
        );
        let on = PoseValue::Plane {
            normal: copy_d,
            offset: 0.0,
        };
        let to = PoseValue::Plane {
            normal: d,
            offset: 0.25,
        };
        let charted = Charted {
            on: &on,
            to: &to,
            against: false,
            orient: Orientation::IDENTITY,
        };
        let at = chart
            .least()
            .standing_at(Point3::new(0.4, -0.3, 0.25))
            .unwrap()
            .to_affine();
        assert_eq!(
            read_back(Some(charted), &at, &coords[..], band, tol),
            [None, None],
            "a refused span reads back no slide"
        );
    }

    /// The refusal a settle of slides that do not span answers.
    fn refuses_slides_do_not_span(refused: &crate::NodeErrorKind) -> bool {
        matches!(
            refused,
            crate::NodeErrorKind::Mate(m) if matches!(
                **m,
                super::MateFault::NoChart {
                    why: super::NoChartWhy::SlidesDoNotSpan { .. },
                    ..
                }
            )
        )
    }

    /// **The settle places carried slides exactly where the read-back
    /// reads them, across their span's band edge**: carried `x` and `y`
    /// beside a copy direction `(1, 1, s)` on the target's plane `z`, `s`
    /// stepped across the edge where their span is decided (`K·ε` over
    /// the session box). There the component of `n` along the unwritten
    /// axis, about `s/√2`, and the determinant of the slides' parts in the
    /// plane, about `√2·s`, stand a factor of two apart. At every step the
    /// settle places the copy where the read-back answers, and refuses
    /// `SlidesDoNotSpan` where it reads nothing; the values it reads
    /// replay to the copy's part in the plane. *Breaks if* the settle and
    /// the read-back decide the span by two quantities: the read-back
    /// then answers values for slides whose placement refuses them.
    #[test]
    fn the_settle_places_carried_slides_exactly_where_the_read_back_reads_them() {
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).expect("a band");
        let unit = |v: Vec3<f64>| UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band).unwrap();
        let d = UnitVec3::exact_z();
        let edge = tol.k() * tol.eps() / geom_core::tolerance::SESSION_BOX_EXTENT;
        let (mut placed, mut refused) = (0, 0);
        for f in [0.5_f64, 0.9, 1.0, 1.2, 2.0] {
            let s = f * edge;
            let copy_d = unit(Vec3::new(1.0, 1.0, s));
            let chart = Chart::charted(
                d,
                copy_d,
                Seat::Depth(0.25),
                false,
                Orientation::IDENTITY,
                geom_core::Lever::session_box(),
                band,
                Mint::Decided(tol),
            )
            .expect("a chart off the pole");
            let rest = chart
                .least()
                .standing_at(Point3::new(0.4, -0.3, 0.25))
                .unwrap();
            let coset = Coset {
                subgroup: Subgroup::Planar { normal: d },
                representative: rest,
            };
            let value = |k: u32, coord, by| ReadValue {
                value: MateRef::new(RecipeNodeId::WORLD, ConstraintId(crate::MintId::new(k, 1))),
                coord,
                by,
                turns: None,
                line: None,
            };
            let values = [
                value(1, Coord::slide(TargetAxis::X), 0.031),
                value(2, Coord::slide(TargetAxis::Y), -0.0175),
            ];
            let coords = [values[0].coord, values[1].coord];
            let settled = settle(coset, &values, Some(chart));
            let on = PoseValue::Plane {
                normal: copy_d,
                offset: 0.0,
            };
            let to = PoseValue::Plane {
                normal: d,
                offset: 0.25,
            };
            let charted = Charted {
                on: &on,
                to: &to,
                against: false,
                orient: Orientation::IDENTITY,
            };
            let at = settled.as_ref().map_or(rest, Clone::clone);
            let read = read_back(Some(charted), &at.to_affine(), &coords[..], band, tol);
            assert!(
                matches!(
                    (&settled, &read[..]),
                    (Ok(_), [Some(_), Some(_)]) | (Err(_), [None, None])
                ),
                "s {s:e}: the settle answers {settled:?}, the read-back {read:?}"
            );
            if let (Ok(_), &[Some(x), Some(y)]) = (&settled, &read[..]) {
                let u = |c: &Coord| chart.slide_direction(c, None).unwrap().dir;
                let replay = u(&coords[0]) * x + u(&coords[1]) * y;
                let part = chart.part_left(at.origin() - Point3::origin());
                assert!(
                    (replay - part).norm() <= 1e-12,
                    "s {s:e}: the values {x}, {y} replay to {replay:?}, the copy's part {part:?}"
                );
                placed += 1;
            } else if let Err(why) = &settled {
                assert!(
                    refuses_slides_do_not_span(why),
                    "s {s:e}: refuses typed: {why:?}"
                );
                refused += 1;
            }
        }
        assert!(
            placed >= 1 && refused >= 1,
            "the steps straddle the edge: {placed} placed, {refused} refused"
        );
    }

    /// **A carried slide across an axis mate's line reads back nothing,
    /// as the settle refuses it**: an axis mate along the target's `z`,
    /// the copy's axis its own `z`, so `n` is the target axis `z` and the
    /// line leaves the slide along carried `z` alone. A slide written
    /// along carried `x` runs across the line: the settle refuses
    /// `SlidesDoNotSpan` and the read-back reads no value, while the slide
    /// along `z` places and reads back the value written. *Breaks if* the
    /// read-back reads a lone slide by its dot product with no verdict,
    /// answering a value for a slide the line fixes.
    #[test]
    fn a_carried_slide_across_an_axis_mates_line_reads_back_nothing() {
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).expect("a band");
        let d = UnitVec3::exact_z();
        let chart = Chart::charted(
            d,
            d,
            Seat::Line {
                foot: Point3::origin(),
                copy_foot: Point3::origin(),
            },
            false,
            Orientation::IDENTITY,
            geom_core::Lever::session_box(),
            band,
            Mint::Decided(tol),
        )
        .expect("a chart off the pole");
        let line = PoseValue::Axis(crate::pose::AxisLine::through(Point3::origin(), d));
        let charted = Charted {
            on: &line,
            to: &line,
            against: false,
            orient: Orientation::IDENTITY,
        };
        for (axis, spans) in [(TargetAxis::X, false), (TargetAxis::Z, true)] {
            let rest = chart.least();
            let coset = Coset {
                subgroup: Subgroup::Cylindrical {
                    point: Point3::origin(),
                    direction: d,
                },
                representative: rest,
            };
            let values = [ReadValue {
                value: MateRef::new(RecipeNodeId::WORLD, ConstraintId(crate::MintId::new(1, 1))),
                coord: Coord::slide(axis),
                by: 0.031,
                turns: None,
                line: None,
            }];
            let settled = settle(coset, &values, Some(chart));
            let at = settled.as_ref().map_or(rest, Clone::clone);
            let read = read_back(
                Some(charted),
                &at.to_affine(),
                &[values[0].coord],
                band,
                tol,
            );
            if spans {
                let at = settled.expect("a slide along the line places");
                assert!(
                    (at.origin() - Point3::new(0.0, 0.0, 0.031)).norm() <= tol.eps(),
                    "{axis:?}: the copy stands at {:?}",
                    at.origin()
                );
                assert!(
                    matches!(read[..], [Some(z)] if (z - 0.031).abs() <= tol.eps()),
                    "{axis:?}: a slide along the line reads back the value written: {read:?}"
                );
            } else {
                assert!(
                    settled.as_ref().is_err_and(refuses_slides_do_not_span),
                    "{axis:?}: a slide across the line refuses typed: {settled:?}"
                );
                assert_eq!(
                    read,
                    [None],
                    "{axis:?}: a slide across the line reads back nothing"
                );
            }
        }
    }

    /// **Beside a mate whose direction is oblique in the source's own
    /// coordinates, a carried slide moves the copy exactly its value, in
    /// what the mate leaves**: a rest of a face whose normal is no axis
    /// of the source, its carried `x` and `y` running along their parts
    /// in the plane. Moving one slide by `δ` moves the copy `δ` along
    /// that part, and the copy stays on the plane. *Breaks if* a carried
    /// axis off the plane is read as the copy's origin measured along
    /// it, which steps `δ` by more than `δ`.
    #[test]
    fn an_oblique_charts_carried_slide_moves_its_value_along_its_part_in_the_plane() {
        let band = Band::linear(geom_core::Tol::witness()).expect("a band");
        let unit = |v: Vec3<f64>| UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band).unwrap();
        let d = unit(Vec3::new(0.0, 0.0, 1.0));
        let copy_d = unit(Vec3::new(1.0, 1.0, 1.0));
        let chart = Chart::charted(
            d,
            copy_d,
            Seat::Depth(0.25),
            false,
            Orientation::IDENTITY,
            geom_core::Lever::session_box(),
            band,
            Mint::Decided(geom_core::Tol::witness()),
        )
        .expect("a chart off the pole");
        assert!(
            chart.aligned.is_none(),
            "the source's mated direction is no axis"
        );
        let seat = d.get() * 0.25;
        let start = chart
            .least()
            .standing_at(Point3::new(seat.x, seat.y, seat.z))
            .unwrap();
        let coset = Coset {
            subgroup: Subgroup::Planar { normal: d },
            representative: start,
        };
        let at = |x: f64, y: f64| {
            let values = [
                ReadValue {
                    value: MateRef::new(
                        RecipeNodeId::WORLD,
                        ConstraintId(crate::MintId::new(1, 1)),
                    ),
                    coord: Coord::slide(TargetAxis::X),
                    by: x,
                    turns: None,
                    line: None,
                },
                ReadValue {
                    value: MateRef::new(
                        RecipeNodeId::WORLD,
                        ConstraintId(crate::MintId::new(2, 1)),
                    ),
                    coord: Coord::slide(TargetAxis::Y),
                    by: y,
                    turns: None,
                    line: None,
                },
            ];
            settle(coset, &values, Some(chart))
                .expect("the slides span")
                .to_affine()
                .translation
        };
        let (zero, x, y) = (at(0.0, 0.0), at(0.02, 0.0), at(0.0, -0.03));
        for (moved, by, label) in [(x - zero, 0.02, "x"), (y - zero, 0.03, "y")] {
            assert!(
                (moved.norm() - by).abs() < 1e-12,
                "the slide along {label} moves the copy {}, not {by}",
                moved.norm()
            );
            assert!(
                moved.dot(d.get()).abs() < 1e-12,
                "the slide along {label} stays on the plane"
            );
        }
        assert!(
            (zero.dot(d.get()) - 0.25).abs() < 1e-12,
            "the copy rests on the plane"
        );
        // Its zero is where the mate seats it: the plane's point nearest
        // the target's origin.
        assert!(
            (zero - d.get() * 0.25).norm() < 1e-12,
            "zero is the seat: {zero:?}"
        );
    }

    /// **At the dual scalar a chart whose mated directions agree only in
    /// value keeps its least turn's derivative**: the copy's direction `x̂`
    /// and the target's `(cos t, sin t, 0)` seeded at `t = 0`. The chart's
    /// least turn is the rotation about `z` by `t`, so its carried `x` axis
    /// moves at `ŷ` and its carried `y` axis at `−x̂`. The chart selects the
    /// identity's branch, as the `f64` build does. *Breaks if* that branch
    /// answers a constant identity in place of the least turn.
    #[test]
    fn a_dual_chart_one_direction_only_in_value_keeps_its_derivative() {
        use geom_core::Dual;
        let band = Band::linear(geom_core::Tol::witness()).expect("a band");
        let d = |v: f64, dv: f64| Dual {
            value: v,
            deriv: dv,
        };
        let zero = d(0.0, 0.0);
        let unit =
            |v| UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band).expect("a unit direction");
        let copy = unit(Vec3::new(d(1.0, 0.0), zero, zero));
        let target = unit(Vec3::new(d(1.0, 0.0), d(0.0, 1.0), zero));
        let chart = Chart::charted(
            target,
            copy,
            Seat::Free,
            false,
            Orientation::IDENTITY,
            geom_core::Lever::session_box(),
            band,
            Mint::Decided(geom_core::Tol::witness()),
        )
        .expect("a chart off the pole");
        let deriv = |v: Vec3<Dual<f64>>| [v.x.deriv, v.y.deriv, v.z.deriv];
        assert_eq!(deriv(chart.carried(0)), [0.0, 1.0, 0.0], "S'·x̂ is ŷ");
        assert_eq!(deriv(chart.carried(1)), [-1.0, 0.0, 0.0], "S'·ŷ is −x̂");
    }

    /// **A mate whose directions, offsets and values move with four
    /// parameters**, all at zero where the copy's mated direction is the
    /// target axis `j` (or its reverse) exactly: `p[0]` tilts that
    /// direction off the axis, `p[1]` tilts the target's, `p[2]` moves
    /// the offsets and the feet, `p[3]` the values.
    #[derive(Debug, Clone, Copy)]
    struct Moving<'a> {
        /// The mate's kind: two planes, two axes or two directions.
        kind: PoseKind,
        /// The target axis the copy's direction is put along, and whether
        /// along its reverse.
        axis: (usize, bool),
        /// Which target axes the copy's own are put along.
        orient: Orientation,
        /// The mated direction where nothing moves, and the unit
        /// direction across it that it tilts toward.
        target: [[f64; 3]; 2],
        /// The mate's sense: `Opposed`, the target's own direction is the
        /// mated one reversed.
        sense: MateSense,
        /// The slides.
        slides: &'a [Coord],
        /// Whether the spin is written as a fraction of a turn.
        turned: bool,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum PoseKind {
        Plane,
        Axis,
        Direction,
    }

    impl Moving<'_> {
        /// The copy's motion at `p`, by the calls a placement makes, and
        /// the axis its chart reads the copy's direction along.
        fn placed<T: crate::mate::SolveScalar>(
            &self,
            p: [T; 4],
        ) -> (RigidMotion<T>, Option<usize>) {
            let tol = geom_core::Tol::witness();
            let band = Band::linear(tol).expect("a band");
            let k = T::from_f64;
            let vec = |v: [f64; 3]| Vec3::new(k(v[0]), k(v[1]), k(v[2]));
            let unit =
                |v| UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band).expect("a direction");
            let (j, back) = self.axis;
            let (mut e, mut off) = ([0.0; 3], [0.0; 3]);
            e[j] = if back { -1.0 } else { 1.0 };
            (off[(j + 1) % 3], off[(j + 2) % 3]) = (0.6, 0.8);
            let copy = unit(self.orient.unapply(vec(e) + vec(off) * p[0]));
            let against = self.sense == MateSense::Opposed;
            let own = |v: [f64; 3]| if against { v.map(|x| -x) } else { v };
            let [d, w] = self.target.map(own);
            let target = unit(vec(d) + vec(w) * p[1]);
            let feet = [
                Point3::origin() + vec([0.4, -0.7, 0.2]) + vec([0.3, 0.1, -0.2]) * p[2],
                Point3::origin() + vec([-0.5, 0.6, 1.1]) + vec([-0.4, 0.2, 0.5]) * p[2],
            ];
            let pose = |at, dir| match self.kind {
                PoseKind::Plane => PoseValue::plane_through(at, dir),
                PoseKind::Axis => PoseValue::axis_through(at, dir),
                PoseKind::Direction => PoseValue::Direction { dir },
            };
            let [on, to] = [(feet[0], copy), (feet[1], target)]
                .map(|(at, dir)| crate::mate::solve::tightened(pose(at, dir)));
            let to = self.sense.mated(to);
            let (d, copy_d, seat) = Chart::sides(&on, &to).expect("a mate fixing a direction");
            let chart = Chart::charted(
                d,
                copy_d,
                seat,
                against,
                self.orient,
                geom_core::Lever::session_box(),
                band,
                Mint::Decided(tol),
            )
            .expect("a chart off the pole");
            let value = |i: u32, coord, by, turns| ReadValue {
                value: MateRef::new(RecipeNodeId::WORLD, ConstraintId(crate::MintId::new(i, 1))),
                coord,
                by,
                turns,
                line: None,
            };
            let spin = if self.turned {
                let eighth = crate::expr::Ratio::new(1, 8).expect("an eighth");
                value(1, Coord::SPIN, T::tau() / k(8.0), Some(eighth))
            } else {
                value(1, Coord::SPIN, k(0.4) + p[3], None)
            };
            let mut values = vec![spin];
            let along = heading_of(&PoseValue::Direction { dir: target });
            for (i, coord) in (2..).zip(self.slides) {
                let by = k(0.35 * f64::from(i)) - p[3] * k(f64::from(i));
                values.push(ReadValue {
                    line: matches!(coord, Coord::SlideAlong(_)).then_some(along),
                    ..value(i, *coord, by, None)
                });
            }
            let coset = crate::mate::solve::fold_cosets([(&on, &to)])
                .expect("bounded")
                .expect("one mate meets");
            let motion = settle(coset, &values, Some(chart)).expect("the slides span");
            (motion, chart.aligned)
        }
    }

    /// The entries of a motion, its axes then its origin.
    fn entries<T: crate::mate::SolveScalar>(m: &RigidMotion<T>) -> [T; 12] {
        let (u, v, w, o) = (m.linear().c0, m.linear().c1, m.linear().c2, m.origin());
        [u.x, u.y, u.z, v.x, v.y, v.z, w.x, w.y, w.z, o.x, o.y, o.z]
    }

    /// **A chart whose copy direction is a target axis takes the aligned
    /// construction at every dual, and its tangent is the placement's
    /// derivative**: over each kind of mate, signed axis and set of
    /// slides ([`Moving`]), with each of three targets and each of three
    /// senses and forms of the spin, every target meeting every one of
    /// those over the axes; the orientation steps through the 24, and is
    /// the identity beside a spin written as a fraction of a turn. A
    /// dual's value channel is the plain build's bit for bit, slot `i` of a four-slot build is the
    /// one-slot build seeded on parameter `i`, and each derivative is the
    /// central difference of `f64` placements, which stand off the axis
    /// where the copy's direction tilts and so take the general
    /// construction. *Breaks if* a selection reads the tangent (the
    /// value channels part), or a branch taken on an exact zero returns
    /// what it built without that zero's tangent: a carried axis for a
    /// mated one, the exact axis for the direction read as it, a measured
    /// spin of zero for one that moves.
    #[test]
    fn an_aligned_charts_tangent_is_the_placements_derivative_in_every_slot() {
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Dual64, Dual64x4, DualInterval, Interval, Real, TangentSlot};
        let norm = |v: Vec3<f64>| v * (1.0 / v.norm());
        let oblique = norm(Vec3::new(0.3, -0.2, 0.9));
        let toward = norm(oblique.cross(Vec3::new(1.0, 2.0, 3.0)));
        let flat = |v: Vec3<f64>| [v.x, v.y, v.z];
        let step = 1e-5;
        let (mut cases, mut off_axis) = (0, 0);
        for kind in [PoseKind::Plane, PoseKind::Axis, PoseKind::Direction] {
            let signed = (0..3).flat_map(|j| [(j, false), (j, true)]);
            for (axis, (j, back)) in signed.enumerate() {
                let [own, b, c] =
                    [j, (j + 1) % 3, (j + 2) % 3].map(|a| Coord::slide(TargetAxis::of_index(a)));
                let mated = Coord::Slide(None);
                let read = Coord::SlideAlong(crate::pose::RoleRead::plain(crate::VarId::WORLD));
                let sets = match kind {
                    PoseKind::Plane => vec![vec![b, c]],
                    PoseKind::Axis => vec![vec![mated], vec![own], vec![read]],
                    PoseKind::Direction => vec![vec![own, b, c], vec![mated, b, c]],
                };
                // An axis across the copy's direction, and that direction
                // itself, so nothing is turned where nothing moves.
                let unit_at = |a: usize, v: f64| {
                    let mut e = [0.0; 3];
                    e[a % 3] = v;
                    e
                };
                let mut toward_two = unit_at(j + 1, 0.28);
                toward_two[(j + 2) % 3] = -0.96;
                // Oblique to every axis, on the copy's side of the pole.
                let side = if (flat(oblique)[j] < 0.0) == back {
                    1.0
                } else {
                    -1.0
                };
                let targets = [
                    [flat(oblique * side), flat(toward)],
                    [unit_at(j + 2, 1.0), {
                        let mut w = unit_at(j, 0.8);
                        w[(j + 1) % 3] = -0.6;
                        w
                    }],
                    [unit_at(j, if back { -1.0 } else { 1.0 }), toward_two],
                ];
                let forms = [
                    (MateSense::Same, false),
                    (MateSense::Opposed, false),
                    (
                        if back {
                            MateSense::Opposed
                        } else {
                            MateSense::Same
                        },
                        true,
                    ),
                ];
                for slides in &sets {
                    // Every target with one form; and with the turned one
                    // beside a read slide, the one set whose settle reads
                    // where an exactly zero spin moves the copy's origin.
                    let of = |t: usize| {
                        let form = forms[(t + axis) % 3];
                        let too = (slides == &[read] && !form.1).then_some(forms[2]);
                        [Some(form), too].into_iter().flatten()
                    };
                    let of = (0..3).flat_map(|t| of(t).map(move |form| (targets[t], form)));
                    for (target, (sense, turned)) in of {
                        // The copy's spin measures exactly zero where no
                        // axes are exchanged.
                        let all = Orientation::all();
                        let orient = if turned {
                            Orientation::IDENTITY
                        } else {
                            all[(7 * cases) % all.len()]
                        };
                        let case = Moving {
                            kind,
                            axis: (j, back),
                            orient,
                            target,
                            sense,
                            slides,
                            turned,
                        };
                        cases += 1;
                        let (plain, aligned) = case.placed([0.0; 4]);
                        assert_eq!(aligned, Some(j), "{case:?}: on the axis at f64");
                        let boxed = case.placed([Interval::from_f64(0.0); 4]).0;
                        let (plain, boxed) = (entries(&plain), entries(&boxed));
                        let many: [Dual64x4; 4] = core::array::from_fn(|i| {
                            Dual64x4::seeded(0.0, TangentSlot(i)).expect("four slots")
                        });
                        let (many, aligned) = case.placed(many);
                        assert_eq!(aligned, Some(j), "{case:?}: a dual selects by value");
                        let many = entries(&many);
                        for i in 0..4 {
                            let one = case.placed(core::array::from_fn(|q| {
                                Dual64::new(0.0, if q == i { 1.0 } else { 0.0 })
                            }));
                            let iv = case.placed(core::array::from_fn(|q| {
                                DualInterval::new(
                                    Interval::from_f64(0.0),
                                    Interval::from_f64(if q == i { 1.0 } else { 0.0 }),
                                )
                            }));
                            assert_eq!(
                                (one.1, iv.1),
                                (Some(j), Some(j)),
                                "{case:?}: a dual selects by value"
                            );
                            let (one, iv) = (entries(&one.0), entries(&iv.0));
                            let at = |h: f64| {
                                let (m, on) = case
                                    .placed(core::array::from_fn(|q| if q == i { h } else { 0.0 }));
                                (entries(&m), on)
                            };
                            let ((ahead, on), (behind, _)) = (at(step), at(-step));
                            if i == 0 {
                                assert_eq!(on, None, "{case:?}: the tilt leaves the axis");
                                off_axis += 1;
                            }
                            for e in 0..12 {
                                let says = format!("{case:?}, parameter {i}, entry {e}");
                                assert_eq!(
                                    one[e].value.to_bits(),
                                    plain[e].to_bits(),
                                    "{says}: a dual's value is the f64 build's"
                                );
                                assert_eq!(
                                    [iv[e].value.lo().to_bits(), iv[e].value.hi().to_bits()],
                                    [boxed[e].lo().to_bits(), boxed[e].hi().to_bits()],
                                    "{says}: a dual's enclosure is the interval build's"
                                );
                                assert_eq!(
                                    many[e].slot(TangentSlot(i)).map(f64::to_bits),
                                    Some(one[e].deriv.to_bits()),
                                    "{says}: slot {i} is the one-slot build"
                                );
                                let slope = (ahead[e] - behind[e]) / (2.0 * step);
                                let near = 1e-8;
                                assert!(
                                    (one[e].deriv - slope).abs() < near,
                                    "{says}: the tangent {} is not the slope {slope}",
                                    one[e].deriv
                                );
                                let (lo, hi) = (iv[e].deriv.lo(), iv[e].deriv.hi());
                                assert!(
                                    lo - near < slope && slope < hi + near && hi - lo < near,
                                    "{says}: the tangent [{lo}, {hi}] is not the slope {slope}"
                                );
                            }
                        }
                    }
                }
            }
        }
        assert_eq!((cases, off_axis), (120, 120));
    }

    /// **A flag's slide along an axis moves as its line turns off it**:
    /// the line at `x` exactly, turning at a half, slid by two. *Breaks
    /// if* the axis is taken as the constant it is at the point.
    #[test]
    fn a_flags_slide_along_an_axis_moves_as_its_line_turns() {
        use geom_core::test_support::RawEnds as _;
        use geom_core::{DualInterval, Interval, Real, RigidMotion};
        let at = |v: f64, by: f64| {
            let [v, by] = [v, by].map(Interval::from_f64);
            DualInterval::new(v, by)
        };
        let still = at(0.0, 0.0);
        let slide = super::FlagSlide {
            seat: RigidMotion::identity(),
            line: UnitVec3::along(Vec3::new(at(1.0, 0.0), at(0.0, 0.5), still)),
        };
        let by = ReadValue {
            value: MateRef::new(RecipeNodeId::WORLD, ConstraintId(crate::MintId::new(1, 1))),
            coord: Coord::SLIDE,
            by: at(2.0, 3.0),
            turns: None,
            line: None,
        };
        let stood = slide.settle(&[by], None).expect("a finite slide").origin();
        let of = |x: DualInterval| [x.value.lo(), x.value.hi(), x.deriv.lo(), x.deriv.hi()];
        assert_eq!(
            [stood.x, stood.y, stood.z].map(of),
            [[2.0, 2.0, 3.0, 3.0], [0.0, 0.0, 1.0, 1.0], [0.0; 4]]
        );
    }

    /// **A symbol over a dual keeps the tangent of what is read exactly**:
    /// a direction on an axis at a point box that tilts off it, and a spin
    /// of exactly zero that turns, each at `Sym<Dual<Interval>>`. *Breaks
    /// if* `Sym` answers [`SpanLocate::read_exactly`](geom_core::SpanLocate::read_exactly) with the constant
    /// whatever it wraps.
    #[test]
    fn a_symbol_over_a_dual_moves_where_it_is_read_exactly() {
        use crate::mate::SolveScalar;
        use geom_core::test_support::RawEnds as _;
        use geom_core::{DualInterval, Interval, Real, Sym};
        let at = |v: f64, by: f64| {
            let [v, by] = [v, by].map(Interval::from_f64);
            Sym::opaque(DualInterval::new(v, by))
        };
        let rate = |x: Sym<DualInterval>| (x.value().deriv.lo(), x.value().deriv.hi());
        let tilted = UnitVec3::along(Vec3::new(at(0.0, 0.5), at(0.0, 0.0), at(1.0, 0.0)));
        let read = crate::mate::solve::on_its_axis(tilted).get();
        assert_eq!([rate(read.x), rate(read.z)], [(0.5, 0.5), (0.0, 0.0)]);
        let (lo, hi) = rate(Sym::solve_atan2(at(0.0, 0.5), at(2.0, 3.0)));
        assert!(lo <= 0.25 && 0.25 <= hi && hi - lo < 1e-12, "[{lo}, {hi}]");
    }

    /// The band-edge fixture: a target direction `d` oblique to every
    /// axis, and a copy direction `n` that is `−d` tilted by `tau` about
    /// an oblique axis `w` across `d`, so the chord `|n + d|` is
    /// `2·sin(tau/2)`. Returns the chart, or `None` where it refuses,
    /// with `n`, `d` and `w` as `f64`.
    fn band_edge_chart<T: crate::mate::SolveScalar<Value = T>>(
        tau: f64,
        band: Band,
    ) -> (Option<Chart<T>>, [Vec3<f64>; 3]) {
        let norm = |v: Vec3<f64>| v * (1.0 / v.norm());
        let d = norm(Vec3::new(0.3, -0.2, 0.9));
        let w = norm(d.cross(Vec3::new(1.0, 2.0, 3.0)));
        let n = -d * tau.cos() + w.cross(-d) * tau.sin();
        let lift = |v: Vec3<f64>| {
            UnitVec3::new(
                Vec3::new(
                    T::from_computed(v.x),
                    T::from_computed(v.y),
                    T::from_computed(v.z),
                ),
                topo::PoseQueryRead::UnitNorm,
                band,
            )
            .expect("a unit direction")
        };
        let arm = 0.5;
        // The fixture's stated arm, as `Chart::of` levers the chart over
        // the bundle's `Arm`.
        let chart = Chart::charted(
            lift(d),
            lift(n),
            Seat::Free,
            false,
            Orientation::IDENTITY,
            geom_core::test_support::fixture_lever(arm),
            band,
            Mint::Decided(geom_core::Tol::witness()),
        )
        .ok();
        (chart, [n, d, w])
    }

    /// The tilt at which the chart's refusal ends, by bisection on a log
    /// scale: the largest refusing tilt and the smallest building one.
    fn band_edge<T: crate::mate::SolveScalar<Value = T>>(band: Band) -> (f64, f64) {
        let (mut lo, mut hi) = (1e-14_f64, 1e-1_f64);
        assert!(band_edge_chart::<T>(lo, band).0.is_none());
        assert!(band_edge_chart::<T>(hi, band).0.is_some());
        for _ in 0..80 {
            let mid = (lo * hi).sqrt();
            if band_edge_chart::<T>(mid, band).0.is_some() {
                hi = mid
            } else {
                lo = mid
            }
        }
        (lo, hi)
    }

    /// The least turn's image of `v` read off the chart's carried axes,
    /// with `v` lifted into the chart's scalar.
    fn turned<T: crate::mate::SolveScalar<Value = T>>(chart: &Chart<T>, v: Vec3<f64>) -> Vec3<T> {
        let s = chart.least();
        let lift = |x: f64| T::from_computed(x);
        s.linear().c0 * lift(v.x) + s.linear().c1 * lift(v.y) + s.linear().c2 * lift(v.z)
    }

    /// **At `f64` the chart's least turn lands within ε at its band's
    /// edge, at the `2u/chord` rate**: an oblique target and a copy
    /// direction tilted off its pole about an oblique axis, the tilt
    /// bisected to where the refusal ends. Just past it, `S` carries `n`
    /// onto `d` and keeps the turn's axis `w` fixed (the two facts that
    /// make a rotation the least turn), each within ε and within
    /// `2u/|n + d|`, the rate the module doc states. *Breaks if* the
    /// conditioning admits a chord whose turn rounds past ε, or the
    /// spelling near the pole is one whose error does not scale as the
    /// chord does.
    #[test]
    fn the_f64_charts_least_turn_lands_within_eps_at_its_band_edge() {
        let band = Band::linear(geom_core::Tol::witness()).expect("a band");
        let eps = geom_core::Tol::witness().get().eps;
        let (lo, hi) = band_edge::<f64>(band);
        assert!(
            band_edge_chart::<f64>(lo, band).0.is_none(),
            "inside the band it refuses"
        );
        for tau in [hi, hi * 1.2, hi * 10.0, hi * 1e3] {
            let (chart, [n, d, w]) = band_edge_chart::<f64>(tau, band);
            let chart = chart.expect("past the band it charts");
            let chord = (n + d).norm();
            let rate = f64::EPSILON / chord;
            let onto = (turned(&chart, n) - d).norm();
            let axis = (turned(&chart, w) - w).norm();
            for (what, defect) in [("S·n − d", onto), ("S·w − w", axis)] {
                assert!(
                    defect <= eps && defect <= rate,
                    "at tilt {tau:e} (chord {chord:e}) |{what}| = {defect:e}: past ε {eps:e} or the rate {rate:e}"
                );
            }
        }
    }

    /// **At `Interval` the chart's least turn encloses the exact image at
    /// its band's edge, and is wider than ε there**: the fixture of
    /// [`the_f64_charts_least_turn_lands_within_eps_at_its_band_edge`].
    /// `S·n` contains `d` at every tilt past the edge, and its widest
    /// component stays within `32u/|n + d|`, at every ε. At the edge itself,
    /// at the default ε, that width is about 12ε, wider than ε, which
    /// `work/onehome/the-interval-charts-least-turn-is-wider-than-eps-at-its-band-edge.md`
    /// records; this row pins both until that row moves the edge.
    /// *Breaks if* the enclosure loses `d` (unsound), widens past the
    /// rate, or narrows to within ε at the edge (close the row).
    #[test]
    fn the_interval_charts_least_turn_encloses_its_image_at_its_band_edge() {
        use geom_core::test_support::RawEnds as _;
        let band = Band::linear(geom_core::Tol::witness()).expect("a band");
        let eps = geom_core::Tol::witness().get().eps;
        let (lo, hi) = band_edge::<geom_core::Interval>(band);
        assert!(
            band_edge_chart::<geom_core::Interval>(lo, band).0.is_none(),
            "inside the band it refuses"
        );
        let width = |tau: f64| {
            let (chart, [n, d, _]) = band_edge_chart::<geom_core::Interval>(tau, band);
            let image = turned(&chart.expect("past the band it charts"), n);
            let chord = (n + d).norm();
            for (c, v) in [(image.x, d.x), (image.y, d.y), (image.z, d.z)] {
                assert!(
                    c.lo() <= v && v <= c.hi(),
                    "at tilt {tau:e} {c:?} loses {v}"
                );
            }
            let wide = [image.x, image.y, image.z]
                .map(|c| c.hi() - c.lo())
                .into_iter()
                .fold(0.0, f64::max);
            let rate = 32.0 * f64::EPSILON / 2.0 / chord;
            assert!(
                wide <= rate,
                "at tilt {tau:e} the width {wide:e} passes the rate {rate:e}"
            );
            wide
        };
        // The rate is the near-pole growth, `1/chord`; far from the pole
        // the width's absolute part (some tens of u) passes it, so the
        // tilts stop at 0.05 rad. At the least ε the edge sits at about
        // 2.9e-4 (the reach there is about 3.5e3), and `hi·1e3` would read
        // a chord of 0.29, where the rate is 1.2e-14 and the width 1.7e-14.
        for tau in [hi * 1.2, hi * 10.0, hi * 1e3].map(|t| t.min(0.05)) {
            width(tau);
        }
        let at_edge = width(hi);
        // The row measured the edge at the default ε; elsewhere the edge
        // sits where another verdict binds, and only the rate is pinned.
        if eps == geom_core::tolerance::DEFAULT_EPS {
            assert!(
                at_edge > eps,
                "the width at the edge, {at_edge:e}, is within ε {eps:e}: close the row this pins"
            );
        }
    }
}
