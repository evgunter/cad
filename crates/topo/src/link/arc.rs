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
//! [`ends_by`] and [`meet`] place the line of two faces' tangent planes on
//! their arcs. **They are first order only.** Two tangent planes that are
//! one to the band have no line, and [`Meeting::Tangent`] says so: it is
//! not a claim that the faces overlap, touch or miss each other.

use geom_core::{Band, Decide, Point3, Sign, UnitVec3, Vec3};

use super::metric::{self, Distance, Reading};
use super::picture::Picture;
use super::{Dir, LinkRead, TouchUnread, Unsettled, turn_unread};
use geom_core::ladder::{FreeOf, Undecided, argmin_decided};

geom_core::decisions! {
    /// How the arcs of two faces meet at a point.
    pub enum ArcRead {
        /// Two faces' tangent planes meet in a line.
        ///
        /// How far one face's unit normal stands from the other's, or from
        /// its opposite, at the stretch that both faces run from the point,
        /// in metres. Zero is one tangent plane ([`Meeting::Tangent`]).
        Planes,
        /// That distance's two readings disagree.
        PlanesStraddle,
    }
}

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

impl Way {
    /// The side that the sweep goes on to.
    fn into_side(self) -> Sign {
        match self {
            Self::Falls => Sign::Negative,
            Self::Rises => Sign::Positive,
        }
    }
}

/// **A face's cell at a point, as [`meet`] reads it**: its outward normal,
/// how far it runs from the point, and one arc of it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cell<T: Decide> {
    /// The face's outward normal at the point.
    pub normal: UnitVec3<T>,
    /// How far the face runs from the point: what its plane is read over.
    pub reach: geom_brep::LeverBounds<T>,
    /// The arc: the rays of its leaving edge and of its edge back, and how it
    /// ends where they lie along each other ([`Arc::tie`]). `None` where the
    /// point is inside the face.
    pub arc: Option<(Dir<T>, Dir<T>, Option<Tie>)>,
}

/// How the arcs of two faces meet at a point, to first order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Meeting {
    /// The two tangent planes are one to the band. Where the faces meet, if
    /// they do, is not read at first order.
    Tangent,
    /// The two planes meet in a line. For each of its rays, along
    /// `m_a × m_b` first and opposite second, where it stands on each face's
    /// arc: the faces meet along it where neither is [`On::Off`].
    Line([[On; 2]; 2]),
}

/// **How two faces' arcs at `p` meet** ([`ends_by`], each arc against the
/// other's plane), each end read at its own edge's extent.
///
/// # Errors
///
/// The reading in band that the answer needs. An arc of half a turn whose
/// two ends read on one side of the other's plane contradicts itself within
/// the band, and is [`TouchUnread::InBand`].
pub(crate) fn meet<T: Decide>(
    p: Point3<T>,
    [a, b]: [&Cell<T>; 2],
    band: Band,
) -> Result<Meeting, Unsettled<T>> {
    let rd = Reading::plain(band);
    // Two unit normals apart, and one from the other's opposite: either zero
    // is one plane.
    for other in [b.normal, b.normal.reversed()] {
        let planes = metric::settle_at_arm(
            (ArcRead::Planes, ArcRead::PlanesStraddle),
            a.reach.min(b.reach),
            |l| Distance::apart_at(a.normal, other, l),
            rd,
        )?;
        if planes.sign != Sign::Positive {
            return Ok(Meeting::Tangent);
        }
    }
    // The line along `m_a × m_b` falls through `a`'s sweep and rises
    // through `b`'s.
    let (on_a, on_b) = (
        line_on(p, a, b.normal.get(), band)?,
        line_on(p, b, a.normal.get(), band)?,
    );
    Ok(Meeting::Line([
        [on_a.falls, on_b.rises],
        [on_a.rises, on_b.falls],
    ]))
}

/// **The line of the plane of unit normal `n` through `p` on one face's
/// arc** ([`ends_by`]), each end read at its own edge's extent. The caller
/// has read the two planes apart.
///
/// # Errors
///
/// As [`meet`].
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
            // The direction a quarter turn on, at the end's extent: the
            // side that the sweep goes to as it passes the end.
            match side(Dir::at(UnitVec3::along(m.cross(d.unit().get())), d.arm()))? {
                Sign::Negative => Ok(Way::Falls),
                Sign::Positive => Ok(Way::Rises),
                Sign::Zero => Err(Unsettled::Contradicted),
            }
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

/// **Whether the arc from `out` to `back` about `m` holds the directions just
/// past `start`**, a ray of its plane: inside it, or along the edge that it
/// leaves by.
///
/// # Errors
///
/// [`TouchUnread::PieceInBand`], where the order of the rays is in band.
pub(crate) fn starts_in<T: Decide>(
    p: Point3<T>,
    m: Vec3<T>,
    (out, back, tie): (Dir<T>, Dir<T>, Option<Tie>),
    start: Dir<T>,
    band: Band,
) -> Result<bool, TouchUnread> {
    let rd = Reading::plain(band).into();
    match tie {
        Some(Tie::FullTurn) => return Ok(true),
        Some(Tie::AtStart) => return Ok(false),
        None => {}
    }
    let at = turn_from(p, m, out, start, rd)?;
    if at == Turn::Ahead {
        return Ok(true);
    }
    let end = turn_from(p, m, out, back, rd)?;
    turn_order(p, m, rd, (at, start), (end, back))
        .map(core::cmp::Ordering::is_lt)
        .map_err(|_| TouchUnread::PieceInBand)
}

/// **Whether the ray `end` lies past `out` and no farther than `back`**, on
/// the arc between them about `m`: where a face that starts at `out` ends
/// there.
///
/// # Errors
///
/// [`TouchUnread::PieceInBand`], where the order of the rays is in band.
pub(crate) fn ends_in<T: Decide>(
    p: Point3<T>,
    m: Vec3<T>,
    (out, back): (Dir<T>, Dir<T>),
    end: Dir<T>,
    band: Band,
) -> Result<bool, TouchUnread> {
    let rd = Reading::plain(band).into();
    let at = turn_from(p, m, out, end, rd)?;
    let last = turn_from(p, m, out, back, rd)?;
    Ok(at != Turn::Ahead
        && turn_order(p, m, rd, (at, end), (last, back))
            .map_err(|_| TouchUnread::PieceInBand)?
            .is_le())
}
