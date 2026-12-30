//! **One mate that says what several say together** (DESIGN
//! `[placement.mates]`): which pose two read off one body determine, the
//! order several mates are taken in to make one ([`order_of`], off their
//! kinds), and the mate itself ([`finer_mate`]), written only where it says
//! everything the two it stands for say. [`said_apart`] is the way back:
//! the mates a finer one was made of.

use geom_core::linalg::{Point3, Vec3};
use geom_core::{Band, Tol, UnitVec3};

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

/// **How far apart two poses stand that a mate would bring together**,
/// measured where another mate stands the copy ([`stands_apart`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gap {
    /// Their directions, by this many radians. How far apart they then are
    /// depends on where along them it is asked, and is not said.
    Angle(f64),
    /// They face one way, and stand this many metres apart.
    Distance(f64),
}

/// Its number, in degrees or metres.
impl core::fmt::Display for Gap {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use geom_core::{Dimension, Notation, Tell as _, Told};
        let (told, notation) = match self {
            Self::Angle(by) => (
                Told::computed(by, Dimension::Angle),
                Notation {
                    angle: geom_core::quantity::DEG,
                    ..Notation::CANONICAL
                },
            ),
            Self::Distance(by) => (Told::computed(by, Dimension::Length), Notation::CANONICAL),
        };
        write!(f, "{}", told.told_in(notation))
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
    /// An axis and a plane that is square to it on neither part: a pivot
    /// leaves a turn that the plane mate does not. Where the plane is square
    /// to the axis on one part, every turn leaves the two as far apart, and
    /// the pivot is as near as they come ([`Self::Misfit`]).
    NotSquare,
    /// The two stand to each other otherwise on the copy than on the
    /// target, so no copy holds both.
    Misfit {
        /// The kind of the one mate.
        kind: K,
        /// How far apart what `by` reads stands with `held` in place;
        /// `None` where the two are of kinds that have no one number for it.
        apart: Option<Gap>,
        /// **The one mate**, which holds `held` and brings `by` as near as
        /// that lets it: what an author who accepts the difference writes.
        one: Box<Mating>,
    },
    /// The tolerance cannot tell whether the one mate holds both.
    Undecided {
        /// The kind of the one mate.
        kind: K,
        /// The one mate, as [`Self::Misfit`] has it.
        one: Box<Mating>,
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

    /// **The mate that holds the `held` one whole and the `by` one where it
    /// can**, where the refusal is only that it does not hold both.
    #[must_use]
    pub fn one(&self) -> Option<&Mating> {
        match self {
            Self::Misfit { one, .. } | Self::Undecided { one, .. } => Some(one),
            _ => None,
        }
    }

    /// How far apart what `by` reads then stands, where that is measured.
    #[must_use]
    pub fn apart(&self) -> Option<Gap> {
        match self {
            Self::Misfit { apart, .. } => *apart,
            _ => None,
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
                 plane mate does not. Recourse: take the axis with the plane's normal, which \
                 ends the turn and leaves the slide, or write one frame mate, each side the \
                 frame through the axis and a point off it (`PoseDef.through`)",
            ),
            Self::Misfit { kind, apart, .. } => {
                let stands = match apart {
                    Some(by) => format!(
                        "with the `held` mate in place, what the `by` mate reads stands {by} apart"
                    ),
                    None => "what they read stands at another angle or another distance on the \
                             copy than on the target"
                        .to_owned(),
                };
                say!(
                    f,
                    format_args!(
                        "no copy holds both mates: {stands}. Recourse: write the other sense in \
                         one of them where it was read the wrong way round, or accept the \
                         difference and write the {kind} mate that this refusal carries as \
                         `one`, which holds the `held` mate and meets the `by` mate where it can"
                    )
                )
            }
            Self::Undecided { kind, .. } => say!(
                f,
                format_args!(
                    "the tolerance cannot tell whether one {kind} mate holds both mates. \
                     Recourse: read faces and edges that stand to each other on the copy as they \
                     do on the target, or write the {kind} mate that this refusal carries as `one`"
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
/// `to`: `held`'s pose, and what cuts it where the cut reads which way round
/// that is ([`crate::pose::CutOf::reads_the_sense_of_by`]).
///
/// An axis read off a straight edge that bounds the plane's own face cuts it
/// nowhere, and the one mate is then the flag of the two. A flag's line lies
/// in its plane, so where the plane mate stands off, the two edges stand off
/// by as much, one over the other, and are not on one line.
///
/// `None` where the kinds determine none in this order. The poses are read
/// against `ev`, an evaluation of `doc`, and the mate is written only where
/// every place it leaves the copy holds both ([`mate_implies`]), but for
/// that offset between two edges.
///
/// # Errors
///
/// [`NoFinerMate`]: a mate the bundle's door would refuse alone, one whose
/// pose does not evaluate, and a pair that the one mate would not say. Where
/// it would hold `held` and only near `by`, the refusal carries it
/// ([`NoFinerMate::one`]) and how far off it leaves `by`
/// ([`NoFinerMate::apart`]).
pub fn finer_mate(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    (held, by): (&Mating, &Mating),
    tol: Tol,
) -> Result<Option<Mating>, NoFinerMate> {
    let mut minted = doc.clone();
    let mut asked = [
        Asked::read(&mut minted, ev, (Paired::Held, held), tol)?,
        Asked::read(&mut minted, ev, (Paired::By, by), tol)?,
    ];
    let Some(cut) = finer_written(doc, held, by) else {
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
    let mut posed = |one: &Mating| {
        let mut pose = |side| {
            let read = one.side(side);
            let var = crate::edit::mint_side(&mut minted, seat(0, side), read)
                .ok_or(NoFinerMate::Unwritten { side })?;
            crate::eval::bound_pose(&minted, ev, seat(0, side), var, tol).map_err(|error| {
                NoFinerMate::NoFinerPose {
                    side,
                    error: Box::new(error),
                }
            })
        };
        let on = pose(MateSide::On)?;
        Ok((on, mated(one.sensed.map(|s| s.sense), pose(MateSide::To)?)))
    };
    // An edge along a face cuts it at no one point, and is the line of its
    // flag where it bounds it.
    let (one, (on, to)) = match posed(&cut) {
        Ok(poses) => (cut, poses),
        Err(refused) => match along_an_edge(doc, held, by) {
            Some(Along { flag, axis, edge }) if uncut(&refused) => {
                let poses = posed(&flag)?;
                // The edge stands off with its face, which is held whole.
                let nth = usize::from(axis == Paired::By);
                asked[nth] = Asked::read(&mut minted, ev, (axis, &edge), tol)?;
                (flag, poses)
            }
            _ => return Err(refused),
        },
    };
    let kind = to.kind();
    let undecided = |one| NoFinerMate::Undecided {
        kind,
        one: Box::new(one),
    };
    let Some(band) = band else {
        return Err(undecided(one));
    };
    for asked in &asked {
        match mate_implies((&on, &to), (&asked.on, &asked.to), band) {
            Some(true) => {}
            Some(false) => return Err(asked.why((&on, &to), one, band)),
            None => return Err(undecided(one)),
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

    /// Why the one mate `written`, of the poses `one`, does not hold this
    /// one.
    fn why(
        &self,
        one: (&PoseValue<f64>, &PoseValue<f64>),
        written: Mating,
        band: Band,
    ) -> NoFinerMate {
        let kind = one.1.kind();
        let apart = stands_apart(one, (&self.on, &self.to), band);
        let misfit = NoFinerMate::Misfit {
            kind,
            apart,
            one: Box::new(written),
        };
        let (Some(on), Some(to)) = (one_direction(&self.on), one_direction(&self.to)) else {
            return misfit;
        };
        let faces = |dir| {
            let asks = [on, dir].map(|dir| PoseValue::Direction { dir });
            mate_implies(one, (&asks[0], &asks[1]), band) == Some(true)
        };
        // Past a right angle, it is the sense that they contradict and not
        // the shapes that differ.
        let over = matches!(apart, Some(Gap::Angle(by)) if by > core::f64::consts::FRAC_PI_2);
        if over || faces(-to) {
            NoFinerMate::Opposite
        } else if kind == K::Pivot && lean(one.0, on, band) && lean(one.1, to, band) {
            NoFinerMate::NotSquare
        } else {
            misfit
        }
    }
}

/// Whether `dir` runs off `pose`'s own direction by more than the tolerance.
fn lean(pose: &PoseValue<f64>, dir: UnitVec3<f64>, band: Band) -> bool {
    one_direction(pose).is_some_and(|own| {
        let off = own.get().cross(dir.get());
        UnitVec3::new(off, topo::PoseQueryRead::UnitNorm, band).is_ok()
    })
}

/// **How far apart the poses of the mate `pair` stand where the mate `held`
/// stands the copy**, each mate its copy's pose and its target's; `None`
/// where `held` holds `pair`, the tolerance cannot tell, or the poses have no
/// one number for it. Where `held` leaves a turn about one direction, it is
/// how far `pair`'s directions stand from that one on the copy, less how far
/// they do on the target, which no turn changes.
///
/// What it measures decides nothing: whether a mate is held is
/// [`mate_implies`]'s to say.
#[must_use]
pub fn stands_apart(
    held: (&PoseValue<f64>, &PoseValue<f64>),
    pair: (&PoseValue<f64>, &PoseValue<f64>),
    band: Band,
) -> Option<Gap> {
    if mate_implies(held, pair, band) != Some(false) {
        return None;
    }
    let at = super::solve::mate_coset(held.0, held.1)
        .ok()?
        .representative;
    let heads = one_direction(pair.0).zip(one_direction(pair.1));
    if let Some((on, to)) = heads
        && stand_alike(held, (on, to), band) != Some(true)
    {
        let own = one_direction(held.0).zip(one_direction(held.1));
        return Some(Gap::Angle(match own {
            Some((own_on, own_to)) => {
                (angle(own_on.get(), on.get()) - angle(own_to.get(), to.get())).abs()
            }
            None => angle(at.transform_vec(on.get()), to.get()),
        }));
    }
    let point = |pose: &PoseValue<f64>| at.transform_point(super::solve::pose_origin(pose));
    let by = match pair {
        (PoseValue::Plane { .. } | PoseValue::Axis(_) | PoseValue::Point { .. }, to) => {
            crate::pose::pose_distance(to, point(pair.0))?.abs()
        }
        (PoseValue::Pivot { .. }, PoseValue::Pivot { point: to, .. }) => {
            (point(pair.0) - *to).norm()
        }
        _ => return None,
    };
    // What parts them is then no distance.
    (by > band.zero()).then_some(Gap::Distance(by))
}

/// **The angle between the lines that two mates' own directions run along**,
/// on the copy and on the target, in radians up to a right angle: how far off
/// one looks to the other. `None` where either does not evaluate, or brings
/// no one direction together. Measured for a choice of what to write, and
/// decides nothing.
#[must_use]
pub fn leans(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    (a, b): (&Mating, &Mating),
    tol: Tol,
) -> Option<[f64; 2]> {
    let mut minted = doc.clone();
    let mut heads = |mate| {
        let asked = Asked::read(&mut minted, ev, mate, tol).ok()?;
        Some([one_direction(&asked.on)?, one_direction(&asked.to)?])
    };
    let ([a_on, a_to], [b_on, b_to]) = (heads((Paired::Held, a))?, heads((Paired::By, b))?);
    Some([(a_on, b_on), (a_to, b_to)].map(|(a, b)| {
        let by = angle(a.get(), b.get());
        by.min(core::f64::consts::PI - by)
    }))
}

/// The angle between two unit vectors, in radians.
fn angle(a: Vec3<f64>, b: Vec3<f64>) -> f64 {
    // atan2: user — an angle the user reads
    geom_core::Real::atan2(a.cross(b).norm(), a.dot(b))
}

/// **The one direction of a pose that has one**: a plane's normal, an
/// axis's, a pivot's, or a direction's own.
#[must_use]
pub fn one_direction(pose: &PoseValue<f64>) -> Option<UnitVec3<f64>> {
    match pose {
        PoseValue::Direction { dir } | PoseValue::Pivot { dir, .. } => Some(*dir),
        PoseValue::Axis(line) => Some(line.dir()),
        PoseValue::Plane { normal, .. } => Some(*normal),
        PoseValue::Point { .. } | PoseValue::Flag(_) | PoseValue::Frame(_) => None,
    }
}

/// **Whether a mate's own directions can be brought together with the mate
/// `held` in place**: whether the copy's, `on`, stands to what `held` brings
/// together there at the angle that the target's, `to`, does on the target.
/// `None` where the tolerance cannot tell.
///
/// Where `held` leaves no turn, or leaves one about the direction itself, it
/// is whether `held` has them one already. Where it leaves a turn about one
/// direction, a frame about that towards `on` on the copy, and towards `to`
/// on the target, carries the one onto the other just where the angles are
/// the same.
#[must_use]
pub fn stand_alike(
    held: (&PoseValue<f64>, &PoseValue<f64>),
    (on, to): (UnitVec3<f64>, UnitVec3<f64>),
    band: Band,
) -> Option<bool> {
    let asks = [on, to].map(|dir| PoseValue::Direction { dir });
    let meets = |kept| mate_implies(kept, (&asks[0], &asks[1]), band);
    if meets(held) == Some(true) {
        return Some(true);
    }
    let about = |held: &PoseValue<f64>, toward: UnitVec3<f64>| {
        geom_core::RigidMotion::from_aim_and_reference(
            Point3::origin(),
            one_direction(held)?,
            toward.get(),
            topo::PoseQueryRead::UnitNorm,
            band,
        )
        .ok()
        .map(PoseValue::Frame)
    };
    match about(held.0, on).zip(about(held.1, to)) {
        Some((on, to)) => meets((&on, &to)),
        None => meets(held),
    }
}

/// What `side` turns over, where it is a flip written in place and read
/// plainly. A flip that a variable holds is read by that variable alone:
/// what it turns over may be a pose that no other may read
/// ([`NoFinerMate::Unwritten`]).
fn flipped_read(side: &RoleRead<Operand>) -> Option<RoleRead<Operand>> {
    match (&side.read, side.role) {
        (Operand::Pose(def), None) => match &**def {
            PoseDef::Flip { pose } => Some(pose.clone()),
            _ => None,
        },
        _ => None,
    }
}

/// Whether `refused` is an axis and a plane that do not cross.
fn uncut(refused: &NoFinerMate) -> bool {
    use crate::pose::{CutOf, PoseConstruction};
    matches!(refused, NoFinerMate::NoFinerPose { error, .. } if matches!(
        &**error,
        NodeErrorKind::PoseDegenerate {
            construction: PoseConstruction::Cut {
                cut: CutOf::PlaneByAxis | CutOf::AxisByPlane
            },
            ..
        }
    ))
}

/// What [`along_an_edge`] makes of two mates.
struct Along {
    flag: Mating,
    /// Which of the two is the axis mate.
    axis: Paired,
    /// That mate, its `to` stood off as the plane's is.
    edge: Mating,
}

/// **The flag mate of a plane mate and an axis mate read off edges**, in
/// either order: each side the flag of the plane's face along the edge,
/// stood off and turned over as the plane is. `None` where a side is read
/// off anything but a face and an edge alone, each as it is read: a side that
/// a variable names is read through the name, so the flag reads its face.
fn along_an_edge(doc: &ProfileDoc, held: &Mating, by: &Mating) -> Option<Along> {
    /// `plane` with what it reads of its face put in its place, and its
    /// flips kept where `flips`.
    fn stood(
        doc: &ProfileDoc,
        plane: &RoleRead<Operand>,
        flips: bool,
        face: &dyn Fn(&Operand) -> PoseDef<Operand, crate::Formula>,
    ) -> Option<RoleRead<Operand>> {
        let plane = defined(doc, plane);
        let (Operand::Pose(def), None) = (&plane.read, plane.role) else {
            return None;
        };
        let def = match &**def {
            PoseDef::Plane { face: read } => face(read),
            PoseDef::Slide { pose, along, by } => PoseDef::Slide {
                pose: stood(doc, pose, flips, face)?,
                along: along.clone(),
                by: by.clone(),
            },
            PoseDef::Flip { pose } if flips => PoseDef::Flip {
                pose: stood(doc, pose, flips, face)?,
            },
            PoseDef::Flip { pose } => return stood(doc, pose, flips, face),
            _ => return None,
        };
        Some(RoleRead::plain(Operand::Pose(Box::new(def))))
    }
    let kind = |mate: &Mating| kind_of(doc, &mate.on);
    let (plane, (axis, along)) = match (kind(held)?, kind(by)?) {
        (K::Plane, K::Axis) => (held, (Paired::By, by)),
        (K::Axis, K::Plane) => (by, (Paired::Held, held)),
        _ => return None,
    };
    let is_an_edge = |of: &Operand| match of {
        Operand::Select { names, .. } => {
            (names.iter()).all(|name| name.kind == crate::names::EntityKind::Edge)
        }
        of => super::pin::operand_kind(doc, of) == Some(K::Edge),
    };
    let edge = |side: &RoleRead<Operand>| {
        let side = defined(doc, side);
        match (&side.read, side.role) {
            (Operand::Pose(def), None) => match &**def {
                // A round face's axis is no edge's.
                PoseDef::Axis { of } if is_an_edge(of) => Some(of.clone()),
                _ => None,
            },
            _ => None,
        }
    };
    let (on, to) = (edge(&along.on)?, edge(&along.to)?);
    let flag = |plane: &RoleRead<Operand>, edge: &Operand| {
        stood(doc, plane, true, &|face| PoseDef::Flag {
            face: face.clone(),
            edge: edge.clone(),
        })
    };
    Some(Along {
        flag: Mating {
            on: flag(&plane.on, &on)?,
            to: flag(&turned(plane), &to)?,
            sensed: None,
        },
        axis,
        edge: Mating {
            to: stood(doc, &plane.to, false, &|_| PoseDef::Axis { of: to.clone() })?,
            ..along.clone()
        },
    })
}

/// `side`'s kind, through its role.
fn kind_of(doc: &ProfileDoc, read: &RoleRead<Operand>) -> Option<K> {
    match read.role {
        Some(role) => Some(role.kind()),
        None => super::pin::operand_kind(doc, &read.read),
    }
}

/// `side` with an anonymous variable as its definition.
fn written(doc: &ProfileDoc, side: &RoleRead<Operand>) -> RoleRead<Operand> {
    let read = match &side.read {
        Operand::Var(var) => doc.written_operand(*var),
        other => other.clone(),
    };
    RoleRead {
        read,
        role: side.role,
    }
}

/// `side` with a variable as its definition, whether or not it has a name.
fn defined(doc: &ProfileDoc, side: &RoleRead<Operand>) -> RoleRead<Operand> {
    let read = match &side.read {
        Operand::Var(var) => doc.defining_operand(*var),
        other => other.clone(),
    };
    RoleRead {
        read,
        role: side.role,
    }
}

/// `mate`'s `to`, turned over where it is opposed: by a flip, or by the one
/// it has taken out, since the door takes no flip of a flip that reads
/// through a role.
fn turned(mate: &Mating) -> RoleRead<Operand> {
    if mate.sensed.is_none_or(|s| s.sense == MateSense::Same) {
        return mate.to.clone();
    }
    flipped_read(&mate.to).unwrap_or_else(|| {
        RoleRead::plain(Operand::Pose(Box::new(PoseDef::Flip {
            pose: mate.to.clone(),
        })))
    })
}

/// **Whether mates of `kinds` repeat an equation**, so one bundle refuses
/// them apart ([`super::MateFault::Overconstrained`]): off the kinds alone,
/// as the door reads it.
#[must_use]
pub fn repeat_an_equation(kinds: &[K]) -> bool {
    let families: Vec<SubgroupFamily> = kinds.iter().filter_map(|kind| kind.symmetry()).collect();
    let apart: u8 = families.iter().map(|family| family.codimension()).sum();
    super::pin::residual(families).codimension() != apart
}

/// **The mates a cut mate says, in the order it takes them**: the one held
/// whole, and each after it read for what those before leave open. What
/// [`finer_written`] makes one of, one by one, is the mate again. A mate
/// that is no cut of both its sides by one table, or one of whose parts is
/// no mate the door would take alone, is answered as it is.
///
/// A part whose sense the cut does not read holds none (`sensed` is `None`):
/// what a pivot is cut by, or a flag to a frame, whose flip changes nothing.
#[must_use]
pub fn said_apart(doc: &ProfileDoc, mate: &Mating) -> Vec<Mating> {
    apart(doc, mate).unwrap_or_else(|| vec![mate.clone()])
}

/// [`said_apart`] of a cut; `None` for a mate that is none.
fn apart(doc: &ProfileDoc, mate: &Mating) -> Option<Vec<Mating>> {
    use crate::pose::CutOf;
    let ((on, on_over), (to, to_over)) = (unflipped(doc, &mate.on), unflipped(doc, &mate.to));
    let over = on_over != to_over;
    let cut = |side: &RoleRead<Operand>| match (&side.read, side.role) {
        (Operand::Pose(def), None) => match &**def {
            PoseDef::Cut { pose, by } => Some((
                crate::pose::cut_of(kind_of(doc, pose)?, kind_of(doc, by)?)?,
                [pose.clone(), by.clone()],
            )),
            _ => None,
        },
        _ => None,
    };
    let (of, [held_on, by_on]) = cut(&on)?;
    let (to_of, [held_to, by_to]) = cut(&to)?;
    if of != to_of {
        return None;
    }
    let part = |on, to, sense| alone(doc, on, to, sense);
    let opposed = mate.sensed.is_some_and(|s| s.sense == MateSense::Opposed);
    let orient = mate.orient();
    match of {
        // Turned over, a flag keeps its side, which is across the axis and
        // the way that the direction points.
        CutOf::AxisByDirection => Some(vec![
            part(held_on, held_to, over)?,
            part(by_on, by_to, over)?,
        ]),
        // Turned over, a frame keeps its `x`, which is the direction's.
        CutOf::PivotByDirection => {
            let mut parts = said_apart(doc, &part(held_on, held_to, over)?);
            parts.push(part(by_on, by_to, false)?);
            Some(parts)
        }
        // Turned over, a flag keeps the side its line is cut on.
        CutOf::PlaneByPlane => Some(vec![
            part(held_on, held_to, over)?,
            part(by_on, by_to, false)?,
        ]),
        CutOf::PlaneByAxis | CutOf::AxisByPlane if !over => {
            let mut held = part(held_on, held_to, opposed)?;
            if let Some(sensed) = &mut held.sensed {
                sensed.orient = orient;
            }
            let by = Mating {
                sensed: None,
                ..part(by_on, by_to, false)?
            };
            Some(vec![held, by])
        }
        CutOf::FlagByPlane | CutOf::FlagByAxis if !over => {
            let held = Mating {
                on: held_on,
                to: held_to,
                sensed: None,
            };
            let mut parts = said_apart(doc, &held);
            parts.push(Mating {
                sensed: None,
                ..part(by_on, by_to, false)?
            });
            Some(parts)
        }
        // A frame's half turn is about its `x`, which no flag's is.
        CutOf::PlaneByAxis | CutOf::AxisByPlane | CutOf::FlagByPlane | CutOf::FlagByAxis => None,
    }
}

/// `side` as written with its plain flips taken off, and whether they were
/// odd.
fn unflipped(doc: &ProfileDoc, side: &RoleRead<Operand>) -> (RoleRead<Operand>, bool) {
    let mut at = written(doc, side);
    let mut over = false;
    while let Some(inner) = flipped_read(&at) {
        at = written(doc, &inner);
        over = !over;
    }
    (at, over)
}

/// One pose of a cut mate as a mate alone, opposed where the flips
/// on its two sides and `over` are odd; `None` where a side still reads
/// reversed, which the door refuses.
fn alone(
    doc: &ProfileDoc,
    on: RoleRead<Operand>,
    to: RoleRead<Operand>,
    over: bool,
) -> Option<Mating> {
    let ((on, on_over), (to, to_over)) = (unflipped(doc, &on), unflipped(doc, &to));
    let sense = if (on_over != to_over) != over {
        MateSense::Opposed
    } else {
        MateSense::Same
    };
    let mut minted = doc.clone();
    let mut mint = |side, read| crate::edit::mint_side(&mut minted, seat(0, side), read);
    let stored = Mate {
        on: mint(MateSide::On, &on)?,
        to: mint(MateSide::To, &to)?,
        sensed: Some(Sensed::new(sense)),
    };
    super::reversed_side(&minted, &stored)
        .is_none()
        .then_some(Mating {
            on,
            to,
            sensed: Some(super::SenseWritten::new(sense)),
        })
}

/// **[`finer_mate`]'s cut mate, off the two kinds alone**: nothing is
/// evaluated, so whether it holds both, or evaluates at all, is not said.
/// `None` where the kinds make none in this order.
#[must_use]
pub fn finer_written(doc: &ProfileDoc, held: &Mating, by: &Mating) -> Option<Mating> {
    let kind = |read: &RoleRead<Operand>| kind_of(doc, read);
    let side = |held: &RoleRead<Operand>, by: &RoleRead<Operand>| {
        let made = Operand::Pose(Box::new(finer_pose(held, by, kind)?));
        let of = super::pin::operand_kind(doc, &made);
        Some((RoleRead::plain(made), of?))
    };
    let (on, of) = side(&held.on, &by.on)?;
    let sensed = super::holds_sense(of);
    let whole = if sensed {
        held.to.clone()
    } else {
        turned(held)
    };
    let cut = crate::pose::cut_of(kind(&held.on)?, kind(&by.on)?);
    let across = if cut.is_some_and(crate::pose::CutOf::reads_the_sense_of_by) {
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
