//! **One mate that says what several say together** (DESIGN
//! `[placement.mates]`): which pose two read off one body determine, the
//! order several mates are taken in to make one ([`order_of`], off their
//! kinds), and the mate itself ([`finer_mate`]), written only where it says
//! everything the two it stands for say.

use geom_core::{Band, Tol};

use super::solve::mate_implies;
use super::{Mate, MateSense, MateSide, Mating, Sensed, SubgroupFamily};
use crate::pose::{PoseDef, PoseValue, RoleRead};
use crate::say;
use crate::spoken::{Said, Say, Sentence, Speaker};
use crate::{Evaluation, NodeErrorKind, Operand, ProfileDoc, VarKind as K};

/// **The finer pose two reads off one body determine together**
/// (D10 `[variables.poses]`), `held` whole and `by` read only for what
/// `held` leaves open: `held` cut by `by` ([`crate::pose::cut_kind`]), or
/// the frame through an axis and a point. `kind` answers each read's kind
/// through its role. `None` where the pair, in this order, determines
/// none.
///
/// Read off the two kinds alone, so it measures nothing: whether two that
/// make a finer pose do cross is the evaluation's to say
/// ([`crate::pose::PoseConstruction::Cut`]).
#[must_use]
pub fn finer_pose<R: Clone, S>(
    held: &RoleRead<R>,
    by: &RoleRead<R>,
    kind: impl Fn(&RoleRead<R>) -> Option<K>,
) -> Option<PoseDef<R, S>> {
    use PoseDef;
    let kinds = (kind(held)?, kind(by)?);
    if crate::pose::cut_kind(kinds.0, kinds.1).is_some() {
        return Some(PoseDef::Cut {
            pose: held.clone(),
            by: by.clone(),
        });
    }
    (kinds == (K::Axis, K::Point)).then(|| PoseDef::Through {
        axis: held.clone(),
        point: by.clone(),
    })
}

/// **Which of the two mates [`finer_mate`] is handed.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paired {
    /// The one held whole.
    Held,
    /// The one read for what the first leaves open.
    By,
}

impl Paired {
    /// Its argument's name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Held => "held",
            Self::By => "by",
        }
    }
}

/// **Why no one mate says what two say** ([`finer_mate`]), where their
/// kinds would make one.
#[derive(Debug, Clone)]
pub enum NoFinerMate {
    /// A mate of two kinds, refused alone too
    /// ([`super::MateFault::KindsDiffer`]).
    KindsDiffer {
        /// Which mate.
        mate: Paired,
        /// Its `on` pose's kind.
        on: K,
        /// Its `to` pose's kind.
        to: K,
    },
    /// A mate holding a sense against its kind, refused alone too
    /// ([`super::MateFault::Unoriented`]).
    Unoriented {
        /// Which mate.
        mate: Paired,
        /// Its kind.
        kind: K,
    },
    /// A sensed mate reading a side reversed, refused alone too
    /// ([`super::MateFault::Reversed`]).
    Reversed {
        /// Which mate.
        mate: Paired,
        /// Which sides, by what flips, and what to write.
        how: super::Reversal,
    },
    /// A side the document's door does not take: a cell or a variable it
    /// does not hold.
    Unread {
        /// Which mate.
        mate: Paired,
        /// The side.
        side: MateSide,
    },
    /// A side that does not evaluate.
    Unevaluated {
        /// Which mate.
        mate: Paired,
        /// The side.
        side: MateSide,
        /// Why.
        error: Box<NodeErrorKind>,
    },
    /// The finer pose of one side does not evaluate: the two do not cross
    /// there.
    NoFinerPose {
        /// The side.
        side: MateSide,
        /// Why.
        error: Box<NodeErrorKind>,
    },
    /// The one mate has a side that the document's door does not take.
    Unwritten {
        /// The side.
        side: MateSide,
    },
    /// One of the two already holds what the other asks.
    OneSays {
        /// Which one.
        mate: Paired,
    },
    /// The two ask the copy to face opposite ways, so no copy holds both.
    Opposite,
    /// An axis and a plane not square to each other, at one angle on the
    /// copy and on the target: a pivot leaves a turn
    /// that the plane mate does not.
    NotSquare,
    /// The two stand to each other otherwise on the copy than on the
    /// target, so no copy holds both.
    Misfit {
        /// The kind of the one mate.
        kind: K,
    },
    /// The tolerance cannot tell whether the one mate holds both.
    Undecided {
        /// The kind of the one mate.
        kind: K,
    },
}

impl NoFinerMate {
    /// The mate at fault, where it is one of the two.
    #[must_use]
    pub fn mate(&self) -> Option<Paired> {
        match self {
            Self::KindsDiffer { mate, .. }
            | Self::Unoriented { mate, .. }
            | Self::Reversed { mate, .. }
            | Self::Unread { mate, .. }
            | Self::Unevaluated { mate, .. }
            | Self::OneSays { mate } => Some(*mate),
            Self::NoFinerPose { .. }
            | Self::Unwritten { .. }
            | Self::Opposite
            | Self::NotSquare
            | Self::Misfit { .. }
            | Self::Undecided { .. } => None,
        }
    }

    /// The side at fault, where it is one side's.
    #[must_use]
    pub fn side(&self) -> Option<MateSide> {
        match self {
            Self::Reversed { how, .. } => Some(how.side),
            Self::Unread { side, .. }
            | Self::Unevaluated { side, .. }
            | Self::NoFinerPose { side, .. }
            | Self::Unwritten { side } => Some(*side),
            Self::KindsDiffer { .. }
            | Self::Unoriented { .. }
            | Self::OneSays { .. }
            | Self::Opposite
            | Self::NotSquare
            | Self::Misfit { .. }
            | Self::Undecided { .. } => None,
        }
    }

    /// The evaluation's own refusal of a pose, where one did not evaluate.
    #[must_use]
    pub fn error(&self) -> Option<&NodeErrorKind> {
        match self {
            Self::Unevaluated { error, .. } | Self::NoFinerPose { error, .. } => Some(error),
            _ => None,
        }
    }
}

impl Say for NoFinerMate {
    fn say(&self, f: &mut Sentence, by: Speaker<'_>) -> core::fmt::Result {
        let the = |mate: &Paired| format!("the `{}` mate", mate.name());
        match self {
            Self::KindsDiffer { mate, on, to } => {
                say!(f, the(mate), super::kinds_differ_said(*on, *to))
            }
            Self::Unoriented { mate, kind } => say!(f, the(mate), super::unoriented_said(*kind)),
            Self::Reversed { mate, how } => say!(
                f,
                the(mate),
                format_args!("'s `{}` side reads its pose", how.side.name()),
                super::reversed_said(how)
            ),
            Self::Unread { mate, side } => say!(
                f,
                the(mate),
                format_args!(
                    "'s `{}` side reads no pose this document holds. Recourse: place a copy by \
                     that mate alone, whose refusal names the read",
                    side.name()
                )
            ),
            Self::Unevaluated { mate, side, error } => say!(
                f,
                the(mate),
                format_args!("'s `{}` pose did not evaluate: ", side.name()),
                Said(&**error, by)
            ),
            Self::NoFinerPose { side, error } => say!(
                f,
                format_args!("on the `{}` side, ", side.name()),
                Said(&**error, by)
            ),
            Self::Unwritten { side } => say!(
                f,
                format_args!(
                    "the one mate's `{}` side is no pose that a document stores. Recourse: read \
                     the two mates off the faces and edges themselves",
                    side.name()
                )
            ),
            Self::OneSays { mate } => say!(
                f,
                the(mate),
                " already holds what the other asks. Recourse: write it alone"
            ),
            Self::Opposite => f.write_str(
                "the two mates ask the copy to face opposite ways, so no copy holds both. \
                 Recourse: write the other sense in one of them",
            ),
            Self::NotSquare => f.write_str(
                "the axis is not square to the plane, so a pivot mate leaves a turn that the \
                 plane mate does not. Recourse: write one frame mate, each side the frame \
                 through the axis and a point off it (`PoseDef.through`)",
            ),
            Self::Misfit { kind } => say!(
                f,
                format_args!(
                    "no copy holds both mates: what they read stands at another angle or another \
                     distance on the copy than on the target. Recourse: write the other sense in \
                     one of them where it was read the wrong way round, or write by hand the \
                     {kind} mate that holds the `held` mate and meets the `by` mate where it can"
                )
            ),
            Self::Undecided { kind } => say!(
                f,
                format_args!(
                    "the tolerance cannot tell whether one {kind} mate holds both mates. \
                     Recourse: read faces and edges that stand to each other on the copy as they \
                     do on the target"
                )
            ),
        }
    }
}

/// Its sentence, each node said by tag.
impl core::fmt::Display for NoFinerMate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, Speaker::TAG, f)
    }
}

impl core::error::Error for NoFinerMate {}

/// **The one mate that says what `held` and `by` say together**, `held`
/// whole: each side the finer pose ([`finer_pose`]) of the two mates'. A
/// pivot mate holds `held`'s sense and orientation. A flag or a frame mate
/// holds none, so what a mate asks opposed is turned over inside its
/// `to`: `held`'s pose, and the plane a flag's side is read off.
///
/// `None` where the kinds determine none in this order. The poses are read
/// against `ev`, an evaluation of `doc`, and the mate is written only where
/// every place it leaves the copy holds both ([`mate_implies`]).
///
/// # Errors
///
/// [`NoFinerMate`]: a mate the bundle's door would refuse alone, one whose
/// pose does not evaluate, and a pair that the one mate would not say.
pub fn finer_mate(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    (held, by): (&Mating, &Mating),
    tol: Tol,
) -> Result<Option<Mating>, NoFinerMate> {
    let mut minted = doc.clone();
    let asked = [
        Asked::read(&mut minted, ev, (Paired::Held, held), tol)?,
        Asked::read(&mut minted, ev, (Paired::By, by), tol)?,
    ];
    let Some(one) = said_together(doc, held, by) else {
        return Ok(None);
    };
    let band = Band::linear(tol).ok();
    let [first, second] = &asked;
    let implies = |kept: &Asked, other: &Asked| {
        let (kept, other) = ((&kept.on, &kept.to), (&other.on, &other.to));
        band.and_then(|band| mate_implies(kept, other, band)) == Some(true)
    };
    for (which, kept, other) in [(Paired::Held, first, second), (Paired::By, second, first)] {
        if implies(kept, other) {
            return Err(NoFinerMate::OneSays { mate: which });
        }
    }
    let pose = |doc: &mut ProfileDoc, side| {
        let read = one.side(side);
        let var = crate::edit::mint_side(doc, seat(0, side), read)
            .ok_or(NoFinerMate::Unwritten { side })?;
        crate::eval::bound_pose(doc, ev, seat(0, side), var, tol).map_err(|error| {
            NoFinerMate::NoFinerPose {
                side,
                error: Box::new(error),
            }
        })
    };
    let on = pose(&mut minted, MateSide::On)?;
    let to = mated(
        one.sensed.map(|s| s.sense),
        pose(&mut minted, MateSide::To)?,
    );
    let kind = to.kind();
    let undecided = NoFinerMate::Undecided { kind };
    let Some(band) = band else {
        return Err(undecided);
    };
    for asked in &asked {
        match mate_implies((&on, &to), (&asked.on, &asked.to), band) {
            Some(true) => {}
            Some(false) => return Err(asked.why((&on, &to), band)),
            None => return Err(undecided),
        }
    }
    Ok(Some(one))
}

/// The seat a side is read at while no bundle holds its mate: the `nth`
/// mate's placeholder.
fn seat(nth: u32, side: MateSide) -> crate::OperandSlot {
    crate::OperandSlot::Side {
        constraint: crate::node::ConstraintId::placeholder(nth),
        side,
    }
}

/// `to` as a mate of `sense` equates the copy's pose with it.
fn mated(sense: Option<MateSense>, to: PoseValue<f64>) -> PoseValue<f64> {
    match sense {
        Some(sense) => sense.mated(to),
        None => to,
    }
}

/// **A mate [`finer_mate`] is handed, read**: its `on` pose, and its `to`
/// as it equates it.
struct Asked {
    on: PoseValue<f64>,
    to: PoseValue<f64>,
}

impl Asked {
    /// `mate`, admitted as a bundle's door admits one and read off `ev`,
    /// its poses minted in `doc`.
    fn read(
        doc: &mut ProfileDoc,
        ev: &Evaluation<f64>,
        (which, mate): (Paired, &Mating),
        tol: Tol,
    ) -> Result<Self, NoFinerMate> {
        let nth = match which {
            Paired::Held => 1,
            Paired::By => 2,
        };
        let mut mint = |side| {
            crate::edit::mint_side(doc, seat(nth, side), mate.side(side))
                .ok_or(NoFinerMate::Unread { mate: which, side })
        };
        let stored: Mate = Mate {
            on: mint(MateSide::On)?,
            to: mint(MateSide::To)?,
            sensed: mate.sensed.map(|s| Sensed::new(s.sense)),
        };
        let unread = |side| NoFinerMate::Unread { mate: which, side };
        let on = super::side_kind(doc, stored.on).ok_or(unread(MateSide::On))?;
        let to = super::side_kind(doc, stored.to).ok_or(unread(MateSide::To))?;
        if on != to {
            return Err(NoFinerMate::KindsDiffer {
                mate: which,
                on,
                to,
            });
        }
        if super::holds_sense(on) != stored.sensed.is_some() {
            return Err(NoFinerMate::Unoriented {
                mate: which,
                kind: on,
            });
        }
        if let Some(how) = super::reversed_side(doc, &stored) {
            return Err(NoFinerMate::Reversed { mate: which, how });
        }
        let pose = |side, var| {
            crate::eval::bound_pose(doc, ev, seat(nth, side), var, tol).map_err(|error| {
                NoFinerMate::Unevaluated {
                    mate: which,
                    side,
                    error: Box::new(error),
                }
            })
        };
        Ok(Self {
            on: pose(MateSide::On, stored.on)?,
            to: mated(stored.sense(), pose(MateSide::To, stored.to)?),
        })
    }

    /// Why the one mate of the poses `one` does not hold this one.
    fn why(&self, one: (&PoseValue<f64>, &PoseValue<f64>), band: Band) -> NoFinerMate {
        let kind = one.1.kind();
        let way = |pose: &PoseValue<f64>| match pose {
            PoseValue::Direction { dir } | PoseValue::Pivot { dir, .. } => Some(*dir),
            PoseValue::Axis(line) => Some(line.dir()),
            PoseValue::Plane { normal, .. } => Some(*normal),
            PoseValue::Point { .. } | PoseValue::Flag(_) | PoseValue::Frame(_) => None,
        };
        let (Some(on), Some(to)) = (way(&self.on), way(&self.to)) else {
            return NoFinerMate::Misfit { kind };
        };
        let faces = |dir| {
            let asks = [on, dir].map(|dir| PoseValue::Direction { dir });
            mate_implies(one, (&asks[0], &asks[1]), band) == Some(true)
        };
        // Whether the two lie at one angle on both sides, neither square: a
        // frame about the pivot's axis towards this direction carries the
        // copy's onto the target's.
        let one_angle = || {
            let about = |pose: &PoseValue<f64>, toward: geom_core::UnitVec3<f64>| {
                let PoseValue::Pivot { point, dir } = pose else {
                    return None;
                };
                let site = topo::PoseQueryRead::UnitNorm;
                geom_core::RigidMotion::from_aim_and_reference(
                    *point,
                    *dir,
                    toward.get(),
                    site,
                    band,
                )
                .ok()
                .map(PoseValue::Frame)
            };
            let framed = about(one.0, on).zip(about(one.1, to));
            let asks = [on, to].map(|dir| PoseValue::Direction { dir });
            framed.is_some_and(|(on, to)| {
                mate_implies((&on, &to), (&asks[0], &asks[1]), band) == Some(true)
            })
        };
        if faces(-to) {
            NoFinerMate::Opposite
        } else if one_angle() {
            NoFinerMate::NotSquare
        } else {
            NoFinerMate::Misfit { kind }
        }
    }
}

/// What `side` turns over, where it is a flip read plainly, written in
/// place or held by a variable.
fn flipped_read(doc: &ProfileDoc, side: &RoleRead<Operand>) -> Option<RoleRead<Operand>> {
    if side.role.is_some() {
        return None;
    }
    let var = match &side.read {
        Operand::Pose(def) => match &**def {
            PoseDef::Flip { pose } => return Some(pose.clone()),
            _ => return None,
        },
        Operand::Var(var) => *var,
        Operand::Name(name) => doc.var_named(name.as_str())?,
        _ => return None,
    };
    match doc.var(var)?.def().pose()? {
        PoseDef::Flip { pose } => Some(RoleRead {
            read: Operand::Var(pose.read),
            role: pose.role,
        }),
        _ => None,
    }
}

/// [`finer_mate`]'s mate, off the two kinds alone.
fn said_together(doc: &ProfileDoc, held: &Mating, by: &Mating) -> Option<Mating> {
    let kind = |read: &RoleRead<Operand>| match read.role {
        Some(role) => Some(role.kind()),
        None => super::pin::operand_kind(doc, &read.read),
    };
    let side = |held: &RoleRead<Operand>, by: &RoleRead<Operand>| {
        let made = Operand::Pose(Box::new(finer_pose(held, by, kind)?));
        let of = super::pin::operand_kind(doc, &made);
        Some((RoleRead::plain(made), of?))
    };
    let (on, of) = side(&held.on, &by.on)?;
    // Turned over by a flip, or by the one it has taken out: the door takes
    // no flip of a flip that reads through a role.
    let turned = |mate: &Mating| {
        if mate.sensed.is_none_or(|s| s.sense == MateSense::Same) {
            return mate.to.clone();
        }
        flipped_read(doc, &mate.to).unwrap_or_else(|| {
            RoleRead::plain(Operand::Pose(Box::new(PoseDef::Flip {
                pose: mate.to.clone(),
            })))
        })
    };
    let sensed = super::holds_sense(of);
    let whole = if sensed {
        held.to.clone()
    } else {
        turned(held)
    };
    let across = if of == K::Flag {
        turned(by)
    } else {
        by.to.clone()
    };
    let (to, other) = side(&whole, &across)?;
    (of == other).then(|| Mating {
        on,
        to,
        sensed: held.sensed.filter(|_| sensed),
    })
}

/// **The one mate that several say together**, by kind and the order they
/// are taken in ([`super::MateFault::Overconstrained`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinerOrder {
    /// The kind of the one mate.
    pub kind: K,
    /// The mates it says, each with its kind: the one held whole first,
    /// and each after it read for what those before leave open
    /// ([`finer_mate`]).
    pub order: Vec<(crate::node::ConstraintId, K)>,
}

/// **The one mate `mates` say together**, read off their families alone
/// ([`finer_pose`]): the first order of them, by the bundle's, in which
/// each makes the pose before it finer. `None` for fewer than two, and
/// where no order does.
pub(crate) fn order_of(
    mates: &[(crate::node::ConstraintId, SubgroupFamily)],
) -> Option<FinerOrder> {
    use crate::pose::PoseAdmits;
    type Kinds = Vec<(crate::node::ConstraintId, K)>;
    fn from(held: FinerOrder, rest: &Kinds) -> Option<FinerOrder> {
        if rest.is_empty() {
            return Some(held);
        }
        (0..rest.len()).find_map(|at| {
            let mut rest = rest.clone();
            let (id, by) = rest.remove(at);
            let finer: PoseDef<K, ()> =
                finer_pose(&RoleRead::plain(held.kind), &RoleRead::plain(by), |read| {
                    Some(read.read)
                })?;
            let mut order = held.order.clone();
            order.push((id, by));
            let kind = finer.kind_over(|&kind| Some(kind))?;
            from(FinerOrder { kind, order }, &rest)
        })
    }
    if mates.len() < 2 {
        return None;
    }
    // Each pose kind's family is its own.
    let kinds: Kinds = mates
        .iter()
        .map(|&(id, family)| {
            let mut poses = PoseAdmits::Any.kinds().iter().copied();
            Some((id, poses.find(|kind| kind.symmetry() == Some(family))?))
        })
        .collect::<Option<_>>()?;
    (0..kinds.len()).find_map(|at| {
        let mut rest = kinds.clone();
        let (id, kind) = rest.remove(at);
        let order = vec![(id, kind)];
        from(FinerOrder { kind, order }, &rest)
    })
}
