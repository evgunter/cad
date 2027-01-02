//! **A face's part of a point: arcs between real edges**, and how two of
//! them meet (`crates/topo/src/link/README.md`, "A face's arcs").
//!
//! A face's boundary passes a point some number of times, at one vertex or
//! at several, or along an edge that the point lies inside. Each pass
//! *leaves* the point along one ray, with the face on its left about the
//! outward normal, and *comes back* along another. The face's directions
//! there are arcs: from each leaving ray counterclockwise to the first ray
//! by which any pass comes back ([`arcs`]). An arc's ends are always edges
//! of the solid, and nothing divides it.
//!
//! What a corner spans between its own two edges is not that: where another
//! pass comes between them, the corner's sector holds directions that are
//! no part of the face.
//!
//! [`line_on`] places the line of another face's tangent plane on an arc, by
//! the arc's two real ends ([`ends_by`]). **It is first order only.** Two
//! tangent planes that are one to the band have no line, and the caller reads
//! them apart before it asks. [`place_in`] and [`common`] read arcs of one
//! plane against each other.

use geom_core::{Band, Decide, NonzeroSign, Point3, Sign, UnitVec3, Vec3};

use super::metric::Reading;
use super::picture::Picture;
use super::{Dir, LinkRead, TouchUnread, Unsettled, turn_unread};
use geom_core::ladder::{Answering, Climb, FreeOf, Rung, Undecided, argmin_decided, climb};

/// Where a direction from `p` lies, turning counterclockwise about the
/// face's outward normal from a reference ray: on it, strictly left of
/// it, straight back, or strictly right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Turn {
    /// Along the reference ray.
    Ahead,
    /// Strictly left of it, under half a turn round.
    Left,
    /// Straight back, half a turn round.
    Back,
    /// Strictly right of it, past half a turn round.
    Right,
}

/// **`q`'s turn about `p` from the ray along `start`**, in the plane of
/// outward normal `m`.
///
/// # Errors
///
/// [`TouchUnread::PieceInBand`], where its side or its lead is in band.
pub(super) fn turn_from<T: Decide, R: Picture<T>>(
    p: Point3<T>,
    m: Vec3<T>,
    start: R,
    q: R,
    rd: R::On,
) -> Result<Turn, TouchUnread> {
    Ok(match start.turn(p, m, q, rd).ok() {
        Some(Sign::Positive) => Turn::Left,
        Some(Sign::Negative) => Turn::Right,
        Some(Sign::Zero) => match start.ahead(p, q, rd).ok() {
            Some(Sign::Positive) => Turn::Ahead,
            Some(Sign::Negative) => Turn::Back,
            _ => return Err(TouchUnread::PieceInBand),
        },
        None => return Err(TouchUnread::PieceInBand),
    })
}

/// **The order of two rays' turns about `p`**, each with its turn from one
/// reference ([`turn_from`]): the turn first, then the side within one
/// turn's half-plane. It keeps why a side read nothing: the decided argmin
/// of [`first_back`] classifies it ([`turn_unread`]), so a poisoned reading
/// stops it rather than being superseded by a candidate that closes the
/// question.
pub(super) fn turn_order<T: Decide, R: Picture<T>>(
    p: Point3<T>,
    m: Vec3<T>,
    rd: R::On,
    a: (Turn, R),
    b: (Turn, R),
) -> Result<core::cmp::Ordering, Undecided<TouchUnread>> {
    use core::cmp::Ordering::{Equal, Greater, Less};
    if a.0 != b.0 {
        return Ok(a.0.cmp(&b.0));
    }
    if matches!(a.0, Turn::Ahead | Turn::Back) {
        return Ok(Equal);
    }
    match a.1.turn(p, m, b.1, rd) {
        Ok(Sign::Positive) => Ok(Less),
        Ok(Sign::Negative) => Ok(Greater),
        Ok(Sign::Zero) => Ok(Equal),
        Err(why) => Err(turn_unread::<T>(why)),
    }
}

/// **How a ray that comes back along the leaving ray ends its arc**: what
/// no first-order reading says, and the caller reads by what the two edges
/// are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tie {
    /// A full turn on: the two sides of one edge, a slit's two edges round
    /// its tip, or a cusp whose face is the turn round outside it.
    FullTurn,
    /// At its start: a cusp whose face is the horn between the two edges,
    /// of no width at first order.
    AtStart,
}

/// A ray by which the face's boundary comes back ([`first_back`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum Coming<R> {
    /// Along this ray.
    Along(R),
    /// Straight back from the leaving ray, by structure: the point lies
    /// inside the one edge that both are of.
    Straight,
}

/// The ray that ends an arc ([`first_back`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Back {
    /// This one of the rays that come back, the first in their order where
    /// several lie along each other, at this turn from the leaving ray.
    At(usize, Turn),
    /// None of them before a full turn: every one comes back along the
    /// leaving ray.
    FullTurn,
}

/// **The first of the rays `backs` counterclockwise from the leaving ray
/// `out`** about the outward normal `m`: where the face that lies left of
/// `out` ends. A face that passes the point more than once does not end at
/// its own pass's ray where another pass comes back before it.
///
/// A ray back along `out` is ordered by `tie`, asked by its index. Two rays
/// back that lie along each other end the arc at one place, so the first
/// given stands for both.
///
/// # Errors
///
/// `tie`'s own, or [`TouchUnread::PieceInBand`] where a turn, or the order
/// of the two nearest, is in band.
pub(super) fn first_back<T: Decide, R: Picture<T>, E: From<TouchUnread>>(
    p: Point3<T>,
    m: Vec3<T>,
    out: R,
    backs: impl IntoIterator<Item = Coming<R>>,
    mut tie: impl FnMut(usize) -> Result<Tie, E>,
    rd: R::On,
) -> Result<Back, E> {
    let mut clear: Vec<(usize, (Turn, R))> = Vec::new();
    for (k, back) in backs.into_iter().enumerate() {
        let (turn, ray) = match back {
            Coming::Along(ray) => (turn_from(p, m, out, ray, rd)?, ray),
            // Its turn is all that is read of it.
            Coming::Straight => (Turn::Back, out),
        };
        if turn == Turn::Ahead {
            match tie(k)? {
                Tie::FullTurn => continue,
                Tie::AtStart => return Ok(Back::At(k, turn)),
            }
        }
        clear.push((k, (turn, ray)));
    }
    // Free of ties: two rays at one turn end the arc at one place.
    let cmp = |a: &(usize, (Turn, R)), b: &(usize, (Turn, R))| {
        turn_order(p, m, rd, a.1, b.1).map(|o| match o {
            core::cmp::Ordering::Less => Sign::Negative,
            core::cmp::Ordering::Equal => Sign::Zero,
            core::cmp::Ordering::Greater => Sign::Positive,
        })
    };
    let nearest = argmin_decided(clear, cmp, FreeOf::Ties).map_err(|unpicked| {
        unpicked.refusal(
            || unreachable!("free of ties, an argmin with no in-band pair picks"),
            // The turn, then the side within one turn's half-plane: a total
            // order, which ranks in no cycle.
            || unreachable!("the turn order ranks in no cycle"),
        )
    })?;
    Ok(nearest.map_or(Back::FullTurn, |(k, (turn, _))| Back::At(k, turn)))
}

/// **One arc of a face at a point**, its ends named by the passes they are
/// of (the indices of [`arcs`]' `passes`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Arc {
    /// The pass whose leaving ray starts it.
    pub out: usize,
    /// The pass whose ray back ends it.
    pub back: usize,
    /// How it ends where that ray lies along the leaving one; `None` where
    /// the two are decided apart.
    pub tie: Option<Tie>,
}

/// Why a face's arcs at a point do not read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ArcsUnread {
    /// A ray in band of another, or what the tie of two needs did not read.
    Unread(TouchUnread),
    /// More than one pass comes back along the ray that pass `out` leaves
    /// by, and none elsewhere, so nothing says which of them ends its arc.
    Tied {
        /// The pass that leaves.
        out: usize,
    },
    /// Leaving rays and rays back do not alternate: two arcs end at pass
    /// `back`'s, so the face would cover the directions between them twice.
    Twice {
        /// The pass both end at.
        back: usize,
    },
}

impl From<TouchUnread> for ArcsUnread {
    fn from(why: TouchUnread) -> Self {
        Self::Unread(why)
    }
}

/// **A face's arcs at the point `p`**, `m` its outward normal there and
/// `passes` each pass's leaving ray and ray back, at whatever vertices: one
/// arc from each leaving ray ([`first_back`]), in the passes' order. No pass
/// gives no arc: the point is inside the face, which holds every direction.
///
/// `tie(out, back)` orders pass `back`'s ray back that lies along pass
/// `out`'s leaving ray. Leaving rays and rays back alternate round the
/// point, so each ray back ends one arc.
///
/// At a cone's apex the rays are rulings, which the caller hands on by their
/// parts square to the axis, `m` the axis that the face's sweep turns about.
/// The meeting table ([`ends_by`]) does not read such an arc: it places a
/// plane's line in a tangent plane, and an apex has none.
///
/// # Errors
///
/// [`ArcsUnread`].
pub(crate) fn arcs<T: Decide, R: Picture<T>>(
    p: Point3<T>,
    m: Vec3<T>,
    passes: &[(R, R)],
    mut tie: impl FnMut(usize, usize) -> Result<Tie, ArcsUnread>,
    rd: R::On,
) -> Result<Vec<Arc>, ArcsUnread> {
    let mut used = vec![false; passes.len()];
    let mut read = Vec::with_capacity(passes.len());
    for (out, &(leaving, _)) in passes.iter().enumerate() {
        let mut tied = Vec::new();
        let back = first_back(
            p,
            m,
            leaving,
            passes.iter().map(|pass| Coming::Along(pass.1)),
            |k| {
                let how = tie(out, k)?;
                tied.push((k, how));
                Ok::<_, ArcsUnread>(how)
            },
            rd,
        )?;
        let arc = match (back, &tied[..]) {
            (Back::At(back, _), _) => Arc {
                out,
                back,
                tie: tied
                    .iter()
                    .find(|&&(k, how)| k == back && how == Tie::AtStart)
                    .map(|_| Tie::AtStart),
            },
            (Back::FullTurn, &[(back, how)]) => Arc {
                out,
                back,
                tie: Some(how),
            },
            (Back::FullTurn, _) => return Err(ArcsUnread::Tied { out }),
        };
        if core::mem::replace(&mut used[arc.back], true) {
            return Err(ArcsUnread::Twice { back: arc.back });
        }
        read.push(arc);
    }
    Ok(read)
}

/// **Where a ray stands on an arc.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum On {
    /// Off it.
    Off,
    /// Strictly inside it.
    Inside,
    /// Along the edge that it leaves by.
    Out,
    /// Along the edge that it comes back by.
    Back,
    /// Along both, which lie along each other.
    Ends,
}

/// Which end of an arc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum End {
    /// The edge that it leaves by.
    Out,
    /// The edge that it comes back by.
    Back,
}

/// How far round an arc turns, against half a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Width {
    /// Under half a turn.
    Under,
    /// Over it, a whole turn among them.
    Over,
}

/// **The two rays of a plane's line on an arc** ([`ends_by`]), told apart by
/// which way the arc's sweep crosses the plane there. `falls` is along
/// `m × n`, `m` the arc's outward normal and `n` the plane's; `rises` is
/// opposite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rays {
    /// The ray where a direction turning counterclockwise goes from the
    /// plane's positive side to its negative one.
    pub falls: On,
    /// The ray where it goes from the negative side to the positive one.
    pub rises: On,
}

/// **The meeting table: where a plane's line lies on an arc**, by the sides
/// of the plane that the arc's two real ends lie on, the leaving one first.
///
/// - *Opposite* sides: the one ray that the sweep crosses by, inside the arc
///   whatever its width.
/// - *One* side: neither under half a turn, and both over it. Only here is
///   the `width` asked.
/// - *An end in the plane* lies along one of the rays, the one that
///   `sweep` tells: which side of the plane a direction just
///   counterclockwise of that end lies on. The other end then says whether
///   the arc goes on past the other ray.
/// - *Both ends in the plane*: along different rays the arc is the half turn
///   between them; along one ray it is the whole turn or a horn, by its
///   `width`.
///
/// Any width is read, and nothing but the two ends is asked: no direction
/// between them is drawn.
///
/// # Errors
///
/// `sweep`'s or `width`'s.
pub(crate) fn ends_by<E>(
    [out, back]: [Sign; 2],
    mut sweep: impl FnMut(End) -> Result<Way, E>,
    width: impl FnOnce() -> Result<Width, E>,
) -> Result<Rays, E> {
    use Sign::{Negative, Positive, Zero};
    let rays = |way: Way, on: On, other: On| match way {
        Way::Falls => Rays {
            falls: on,
            rises: other,
        },
        Way::Rises => Rays {
            falls: other,
            rises: on,
        },
    };
    Ok(match (out, back) {
        (Positive, Negative) => rays(Way::Falls, On::Inside, On::Off),
        (Negative, Positive) => rays(Way::Rises, On::Inside, On::Off),
        (Positive, Positive) | (Negative, Negative) => {
            let on = match width()? {
                Width::Under => On::Off,
                Width::Over => On::Inside,
            };
            Rays {
                falls: on,
                rises: on,
            }
        }
        // Past a leaving edge that falls the sweep is on the negative side
        // until the ray that rises, half a turn on.
        (Zero, Positive | Negative) => {
            let way = sweep(End::Out)?;
            let past = back != way.into_side();
            rays(way, On::Out, if past { On::Inside } else { On::Off })
        }
        // Before an edge back that falls the sweep is on the positive side
        // from the ray that rises, half a turn before.
        (Positive | Negative, Zero) => {
            let way = sweep(End::Back)?;
            let past = out == way.into_side();
            rays(way, On::Back, if past { On::Inside } else { On::Off })
        }
        (Zero, Zero) => {
            let (o, b) = (sweep(End::Out)?, sweep(End::Back)?);
            if o == b {
                let other = match width()? {
                    Width::Under => On::Off,
                    Width::Over => On::Inside,
                };
                rays(o, On::Ends, other)
            } else {
                rays(o, On::Out, On::Back)
            }
        }
    })
}

/// Which way a sweep crosses a plane at one of its line's rays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    /// From its positive side to its negative one.
    Falls,
    /// From its negative side to its positive one.
    Rises,
}

/// **Which way the sweep of a face of outward normal `m` crosses a plane past
/// `along`**, a direction of the face in the plane: the side of a direction a
/// quarter turn on from it, which `side` reads. How far out that is asked is
/// `side`'s: an arc's ([`line_on`]) at the edge's extent, a corner's that the split
/// cuts at its face's reach, and one that a vertex's section reads at the corner's
/// arm, both bounds of it. No two callers read one corner.
///
/// # Errors
///
/// `side`'s.
pub(crate) fn way_past<T: Decide, E>(
    m: Vec3<T>,
    along: Vec3<T>,
    side: impl FnOnce(Vec3<T>) -> Result<NonzeroSign, E>,
) -> Result<Way, E> {
    side(m.cross(along)).map(|side| match side {
        NonzeroSign::Negative => Way::Falls,
        NonzeroSign::Positive => Way::Rises,
    })
}

impl Way {
    /// The side that the sweep goes on to.
    fn into_side(self) -> Sign {
        match self {
            Self::Falls => Sign::Negative,
            Self::Rises => Sign::Positive,
        }
    }
}

/// **A face's cell at a point, as [`line_on`] reads it**: its outward normal
/// and one arc of it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cell<T: Decide> {
    /// The face's outward normal at the point.
    pub normal: UnitVec3<T>,
    /// The arc: the rays of its leaving edge and of its edge back, and how it
    /// ends where they lie along each other ([`Arc::tie`]). `None` where the
    /// point is inside the face.
    pub arc: Option<(Dir<T>, Dir<T>, Option<Tie>)>,
}

/// **The line of the plane of unit normal `n` through `p` on one face's
/// arc** ([`ends_by`]), each end read at its own edge's extent. The caller
/// has read the two planes apart: this places the line of two planes that
/// cross, and says nothing of two that are one to the band.
///
/// # Errors
///
/// The reading in band that the answer needs. An arc of half a turn whose
/// two ends read on one side of the plane contradicts itself within the band,
/// and its width refuses.
pub(crate) fn line_on<T: Decide>(
    p: Point3<T>,
    own: &Cell<T>,
    n: Vec3<T>,
    band: Band,
) -> Result<Rays, Unsettled<T>> {
    let Some((out, back, tie)) = own.arc else {
        return Ok(Rays {
            falls: On::Inside,
            rises: On::Inside,
        });
    };
    let m = own.normal.get();
    let rd = Reading::plain(band);
    let side = |d: Dir<T>| d.side((LinkRead::Plane, LinkRead::PlaneStraddle), n, rd);
    ends_by(
        [side(out)?, side(back)?],
        |end| {
            let d = match end {
                End::Out => out,
                End::Back => back,
            };
            way_past(m, d.unit().get(), |on| {
                match side(Dir::at(UnitVec3::along(on), d.arm()))? {
                    Sign::Negative => Ok(NonzeroSign::Negative),
                    Sign::Positive => Ok(NonzeroSign::Positive),
                    Sign::Zero => Err(Unsettled::Contradicted),
                }
            })
        },
        || match tie {
            Some(Tie::FullTurn) => Ok(Width::Over),
            Some(Tie::AtStart) => Ok(Width::Under),
            None => match Picture::turn(out, p, m, back, rd.into())? {
                Sign::Positive => Ok(Width::Under),
                Sign::Negative => Ok(Width::Over),
                Sign::Zero => Err(out.turn_zero(p, m, back, rd.into())),
            },
        },
    )
}

/// **Where `ray`, a direction of the arc's plane, stands on the arc from
/// `out` to `back`** about `m`, `tie` as [`Arc::tie`].
///
/// # Errors
///
/// [`TouchUnread::PieceInBand`], where the order of the rays is in band.
pub(crate) fn place_in<T: Decide>(
    p: Point3<T>,
    m: Vec3<T>,
    (out, back, tie): (Dir<T>, Dir<T>, Option<Tie>),
    ray: Dir<T>,
    band: Band,
) -> Result<On, TouchUnread> {
    let rd = Reading::plain(band).into();
    let at = turn_from(p, m, out, ray, rd)?;
    Ok(match (tie, at) {
        (None, Turn::Ahead) => On::Out,
        (Some(_), Turn::Ahead) => On::Ends,
        (Some(Tie::FullTurn), _) => On::Inside,
        (Some(Tie::AtStart), _) => On::Off,
        (None, _) => {
            let end = turn_from(p, m, out, back, rd)?;
            match turn_order(p, m, rd, (at, ray), (end, back))
                .map_err(|_| TouchUnread::PieceInBand)?
            {
                core::cmp::Ordering::Less => On::Inside,
                core::cmp::Ordering::Equal => On::Back,
                core::cmp::Ordering::Greater => On::Off,
            }
        }
    })
}

/// One arc by its rays, as [`Cell::arc`] holds it.
pub(crate) type Ends<T> = (Dir<T>, Dir<T>, Option<Tie>);

/// **The direction midway round an arc**, whatever its width; `None` of a
/// horn, which holds none. With `w` the arc's width and `m × d₀` a quarter
/// turn on from its leaving ray `d₀`, it is `sin w · d₀ + (1 − cos w) · m × d₀`
/// to a positive factor, which no width between nothing and a whole turn
/// brings to zero.
pub(crate) fn middle<T: Decide>(m: Vec3<T>, (out, back, tie): Ends<T>) -> Option<Vec3<T>> {
    let (from, to) = (out.unit().get(), back.unit().get());
    let on = m.cross(from);
    match tie {
        Some(Tie::AtStart) => None,
        Some(Tie::FullTurn) => Some(-from),
        None => Some((from * on.dot(to) + on * (T::one() - from.dot(to))).normalize()),
    }
}

/// **Where some arcs of one plane about `m` all lie over each other**: a part
/// that every one of them holds, as an arc of its own. `None`
/// where they share no more than rays. Where arcs share more, one of them
/// starts inside every other or where it starts, so each start is asked in
/// turn, over each list of `lists`, and any answers.
///
/// # Errors
///
/// As [`place_in`], where no start answers.
pub(crate) fn common<T: Decide>(
    p: Point3<T>,
    m: Vec3<T>,
    lists: &[Vec<Ends<T>>],
    band: Band,
) -> Result<Option<Ends<T>>, TouchUnread> {
    let starts = lists
        .iter()
        .flat_map(|arcs| (0..arcs.len()).map(move |k| (arcs, k)));
    // any-climb: pin — arcs_overlap_past_a_start_that_is_in_band
    let read = climb(Answering::Any, starts, |(arcs, k)| {
        match common_from(p, m, arcs, k, band) {
            Ok(Some(part)) => Rung::Answers(Ok(part)),
            Ok(None) => Rung::Passes,
            Err(why) => Rung::refused(why, |why| why.refusal(), Err),
        }
    });
    match read {
        Climb::Answered { answer, .. } => answer.map(Some),
        Climb::Passed => Ok(None),
        Climb::Undecided(why) => Err(why),
    }
}

/// [`common`]'s part from where arc `start` begins; `None` where another does
/// not hold the directions just past it. A whole turn ends where it starts.
fn common_from<T: Decide>(
    p: Point3<T>,
    m: Vec3<T>,
    arcs: &[Ends<T>],
    start: usize,
    band: Band,
) -> Result<Option<Ends<T>>, TouchUnread> {
    let from = arcs[start].0;
    let others = arcs.iter().enumerate().filter(|&(j, _)| j != start);
    // One that does not hold it answers, whatever an earlier one left open.
    // any-climb: pin — an_arc_decided_off_a_start_answers_past_one_in_band
    let off = climb(Answering::Any, others, |(_, &arc)| {
        match place_in(p, m, arc, from, band) {
            Ok(On::Inside | On::Out) => Rung::Passes,
            Ok(On::Ends) if arc.2 == Some(Tie::FullTurn) => Rung::Passes,
            Ok(On::Off | On::Back | On::Ends) => Rung::Answers(Ok(())),
            Err(why) => Rung::refused(why, |why| why.refusal(), Err),
        }
    });
    match off {
        Climb::Answered { answer, .. } => return answer.map(|()| None),
        Climb::Undecided(why) => return Err(why),
        Climb::Passed => {}
    }
    let backs = arcs.iter().map(|arc| Coming::Along(arc.1));
    let full = |_| Ok::<_, TouchUnread>(Tie::FullTurn);
    let rd = Reading::plain(band).into();
    Ok(Some(match first_back(p, m, from, backs, full, rd)? {
        Back::At(k, _) => (from, arcs[k].1, None),
        Back::FullTurn => (from, from, Some(Tie::FullTurn)),
    }))
}
