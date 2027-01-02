//! **The sides of a plane that a corner passes between its two edges**
//! ([`sides_passed`]): how often a plane through a vertex cuts a face there, off
//! the face's own edges. No direction inside the corner is drawn.
//!
//! A plane crosses a face's tangent plane in a line, and where that line's
//! two rays lie in the corner is the meeting table's
//! ([`crate::link::arc::ends_by`]). Going round from the one edge to the
//! other, the corner changes sides at each ray inside it. What is left of
//! that once the two edges have their own sides is what the plane does to
//! the corner:
//!
//! - *nothing*: the two edges say it all;
//! - *a side that neither edge beside it is on*: an arc of the corner with no
//!   edge in it, a corner over half a turn whose edges are on one side among
//!   them. It is an entry of the vertex's cycle as an edge is, and holds
//!   no direction.
//!
//! An edge that leaves along the plane is told apart by its bend, so the arc
//! beside it may lie across from it. The table reads it in the plane, and its
//! own side stands beside what the table says.
//!
//! **An edge is held in the plane over its own length, and a short one is at any
//! bearing** ([`EdgeSide::Held`]). So that it is says nothing of where the
//! corner's farther points are.
//!
//! - *A corner under half a turn between such an edge and one off the plane* passes
//!   nothing: the plane's line leaves by the edge, and its other ray is outside.
//!   Only the corner's turn is asked.
//! - *A corner of half a turn or more* takes such an edge along the plane's line.
//!   Where it stands off the line, the plane's side changes once more, between the
//!   edge and the line's ray beside it. That is left out: both the edge's ends are on
//!   the plane, so the section goes by its far end, whose own corner reads what is
//!   past it.
//! - *A corner under half a turn between two such edges* need not hold a ray at a
//!   quarter turn from either, and there the table takes each edge's *bearing*: the
//!   side that its direction is on at the reach that the sweep is read at.

use geom_brep::sector_shape::{CornerTurn, SectorFault};
use geom_core::{Band, Decide, Sign, Vec3};

use crate::PlaneSide;
use crate::bound_side::Side;
use crate::link::arc::{End, On, Way, Width, ends_by};
use crate::plane_side::EdgeSide;
use crate::sector_shape::SlitTips;
use crate::star::{Star, StarFace};

/// **One entry of a vertex's cycle against a plane**, in the orbit's order, as the
/// split and the pierce read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Entry {
    /// The edge that is this bound of the star.
    Edge(usize),
    /// An arc inside the corner after this bound, on a side of the plane that
    /// neither edge beside it is on.
    Between(usize),
}

impl Entry {
    /// The sector that the directions after the entry lie in, up to the next.
    pub(crate) fn sector(self) -> usize {
        match self {
            Self::Edge(k) | Self::Between(k) => k,
        }
    }

    /// The star's bound that the entry is; `None` of an arc between two.
    pub(crate) fn edge(self) -> Option<usize> {
        match self {
            Self::Edge(k) => Some(k),
            Self::Between(_) => None,
        }
    }
}

/// **The extremal rulings, of a plane of unit normal `normal` through the
/// vertex, inside corner `k` of `star`**, in the orbit's order, where its face is
/// a cone at its apex: none of another, and none where its two `edges`, on
/// opposite sides, say that the plane crosses it once. The plane's side is
/// monotone between them, so their sides are the corner's ([`left_between`]).
/// A caller reads each one's side by its own reading.
///
/// # Errors
///
/// How wide the corner is, or whether a ruling is inside it, in the band.
pub(crate) fn extremal_rulings<T: Decide>(
    star: &Star<T>,
    (k, [own, next]): (usize, [EdgeSide; 2]),
    normal: Vec3<T>,
    tips: &SlitTips,
    band: Band,
) -> Result<Vec<Vec3<T>>, SectorFault> {
    let sector = &star.sectors[k];
    let StarFace::Apex(apex) = sector.at else {
        return Ok(Vec::new());
    };
    if crate::star::apart(own.class().strict(), next.class().strict()) {
        return Ok(Vec::new());
    }
    let (end, start) = (star.bounds[k].dir, star.start(k).dir);
    let bounds = tips.bounds(star.vertex, sector.face, star.bounds.len() == 1);
    let read =
        crate::sector_shape::apex_corner_shape((end, start), sector.arm, &apex, bounds, band)?;
    let window = (start.get(), read.window);
    crate::sector_shape::apex_extrema_inside(&apex, window, normal, sector.arm, band)
}

/// How a corner's face stands to the plane, asked where both its edges
/// leave along it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CornerStand {
    /// The two planes cross.
    Across,
    /// They are one, and the face lies in it or leaves it to this side all
    /// through the corner.
    Along(PlaneSide),
    /// They are one, and the face crosses it along two lines: past the next
    /// edge it is on the side `from`, and it changes at each of the lines' rays
    /// `inside` the corner.
    Lines { from: PlaneSide, inside: usize },
}

/// [`sides_through`], without a side that the edge beside it is on
/// (module docs).
///
/// # Errors
///
/// [`sides_through`]'s.
pub(crate) fn sides_passed<E>(
    edges: [EdgeSide; 2],
    stand: impl FnOnce() -> Result<CornerStand, E>,
    bearing: impl Fn(End) -> Result<Sign, E>,
    sweep: impl Fn(End) -> Result<Way, E>,
    turn: impl Fn() -> Result<CornerTurn, E>,
) -> Result<Vec<PlaneSide>, E> {
    let sides = sides_through(edges, stand, bearing, sweep, turn)?;
    Ok(left_between(edges.map(EdgeSide::class), sides))
}

/// **The sides that a corner passes strictly between its own edge and the
/// next**, in the orbit's order, each once, those that the two edges are on among
/// them: the first and the last say which side the corner has beside each edge, and
/// so whether a change of side is at the edge or inside the corner. None where that
/// needs no asking, the corner being under half a turn and one edge held in the
/// plane: a change is at that edge. `turn` is how the corner turns. `bearing` says which side of the
/// plane an edge that is held in it is on at the corner's reach, asked where both
/// are and the corner is under half a turn, and `sweep` which way a direction turning
/// counterclockwise crosses the plane at one that is taken along it, at that reach.
///
/// # Errors
///
/// `stand`'s, `bearing`'s, `sweep`'s or `turn`'s.
pub(crate) fn sides_through<E>(
    [own, next]: [EdgeSide; 2],
    stand: impl FnOnce() -> Result<CornerStand, E>,
    bearing: impl Fn(End) -> Result<Sign, E>,
    sweep: impl Fn(End) -> Result<Way, E>,
    turn: impl Fn() -> Result<CornerTurn, E>,
) -> Result<Vec<PlaneSide>, E> {
    // The face runs counterclockwise from the next edge to its own.
    let edges = [next, own];
    let held = edges.map(|edge| matches!(edge, EdgeSide::Held(_)));
    let turned = core::cell::OnceCell::new();
    let turn = || match turned.get() {
        Some(&read) => Ok(read),
        None => turn().inspect(|&read| {
            let _ = turned.set(read);
        }),
    };
    if held[0] != held[1] && turn()? == CornerTurn::Convex {
        return Ok(Vec::new());
    }
    let mut inside = Vec::with_capacity(3);
    let stand = match held {
        [true, true] => stand()?,
        _ => CornerStand::Across,
    };
    match stand {
        CornerStand::Along(PlaneSide::On) => {}
        CornerStand::Along(side) => inside.push(side),
        CornerStand::Lines { from, inside: rays } => {
            inside.extend([from, from.opposite()].into_iter().cycle().take(rays + 1));
        }
        CornerStand::Across => {
            let by_bearing = held == [true, true] && turn()? == CornerTurn::Convex;
            let read = |edge, end| match edge {
                EdgeSide::Off(Side::Below) => Ok(Sign::Negative),
                EdgeSide::Off(Side::Above) => Ok(Sign::Positive),
                EdgeSide::Held(_) if by_bearing => bearing(end),
                EdgeSide::Held(_) => Ok(Sign::Zero),
            };
            let ends = [read(edges[0], End::Out)?, read(edges[1], End::Back)?];
            let side = match ends[0] {
                Sign::Negative => PlaneSide::Below,
                _ => PlaneSide::Above,
            };
            let width = || corner_width(turn()?, side, || sweep(End::Out));
            let rays = ends_by(ends, &sweep, width)?;
            let on = [rays.falls, rays.rises];
            let turns = on.iter().filter(|&&on| on == On::Inside).count();
            let from = |on| matches!(on, On::Out | On::Ends);
            let mut side = match ends[0] {
                Sign::Positive => PlaneSide::Above,
                Sign::Negative => PlaneSide::Below,
                Sign::Zero if from(rays.falls) => PlaneSide::Below,
                Sign::Zero => PlaneSide::Above,
            };
            // A horn between two edges along one ray holds no direction to
            // first order.
            if turns > 0 || !on.contains(&On::Ends) {
                inside.push(side);
            }
            for _ in 0..turns {
                side = side.opposite();
                inside.push(side);
            }
        }
    }
    inside.reverse();
    inside.dedup();
    Ok(inside)
}

/// [`sides_passed`]'s `width` of a corner that turns `turn`, both its edges off the
/// plane on `side`. One in a straight line to the band has its edges off the
/// plane by their own reaches and not by the corner's, and the side it goes to
/// past the first of them, `sweep`'s, says which of the two it is.
///
/// # Errors
///
/// `sweep`'s.
fn corner_width<E>(
    turn: CornerTurn,
    side: PlaneSide,
    sweep: impl FnOnce() -> Result<Way, E>,
) -> Result<Width, E> {
    Ok(match turn {
        CornerTurn::Convex => Width::Under,
        CornerTurn::Reflex | CornerTurn::Whole => Width::Over,
        CornerTurn::Straight => match (sweep()?, side) {
            (Way::Falls, PlaneSide::Below) | (Way::Rises, PlaneSide::Above) => Width::Under,
            _ => Width::Over,
        },
    })
}

/// What `sides`, a corner's in the orbit's order, leave between its own edge
/// and the next once the edges have their own: no two alike beside each other,
/// and none alike with the edge beside it. A side alike with the next edge's moves
/// no split. It would stand in the list that [`crate::classify_neighborhood`] hands
/// out, where `m3_pr2_reduce`'s `tangent_edge_aoa_goes_below` and
/// `touching_wedge_bob_goes_above` read that there is none.
pub(crate) fn left_between(
    [own, next]: [PlaneSide; 2],
    sides: impl IntoIterator<Item = PlaneSide>,
) -> Vec<PlaneSide> {
    let mut last = own;
    let mut kept = Vec::new();
    for side in sides {
        if side != last {
            kept.push(side);
            last = side;
        }
    }
    if kept.last() == Some(&next) {
        kept.pop();
    }
    kept
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use core::f64::consts::TAU;

    /// **The sides that a corner passes are those of its own directions**,
    /// walked one by one: corners of every width from every start round the
    /// plane's line, edges in the plane that bend to either side or stay in it
    /// among them. Red where an arc is missed or put twice, or in the order of
    /// the turn and not of the orbit.
    #[test]
    fn the_sides_a_corner_passes_are_its_directions_sides() {
        use PlaneSide::{Above, Below, On};
        let mut seen = [0; 3];
        for from in 0..24 {
            for wide in 1..=24 {
                let of = |k: i32| f64::from(k) * TAU / 24.0;
                let side = |angle: f64| match angle.sin() {
                    s if s > 1e-9 => Above,
                    s if s < -1e-9 => Below,
                    _ => On,
                };
                let bends = |k| match side(of(k)) {
                    On => vec![On, Above, Below],
                    _ => vec![side(of(k))],
                };
                let edge = |k, class| match side(of(k)) {
                    On => EdgeSide::Held(class),
                    Above => EdgeSide::Off(Side::Above),
                    Below => EdgeSide::Off(Side::Below),
                };
                for a in bends(from) {
                    for b in bends(from + wide) {
                        let steps = 24 * wide;
                        let walked = (1..steps)
                            .map(|j| side(of(from) + f64::from(j) * TAU / 576.0))
                            .filter(|&side| side != On);
                        // Back from its own edge to the next, each side once, and
                        // neither edge's own beside it.
                        let mut want: Vec<_> = walked.collect();
                        want.reverse();
                        want.dedup();
                        if want.first() == Some(&b) {
                            want.remove(0);
                        }
                        if want.last() == Some(&a) {
                            want.pop();
                        }
                        let sweep = |end| {
                            let at = of(match end {
                                End::Out => from,
                                End::Back => from + wide,
                            });
                            Ok::<_, ()>(if at.cos() > 0.0 {
                                Way::Rises
                            } else {
                                Way::Falls
                            })
                        };
                        let turn = || {
                            Ok(match wide {
                                ..12 => CornerTurn::Convex,
                                12 => CornerTurn::Straight,
                                13..24 => CornerTurn::Reflex,
                                _ => CornerTurn::Whole,
                            })
                        };
                        let bearing = |_| Ok(Sign::Zero);
                        let edges = [edge(from + wide, b), edge(from, a)];
                        let got =
                            sides_passed(edges, || Ok(CornerStand::Across), bearing, sweep, turn)
                                .unwrap();
                        assert_eq!(got, want, "from {from}, {wide} wide, {b:?} back to {a:?}");
                        seen[got.len()] += 1;
                    }
                }
            }
        }
        assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
    }

    /// **An edge that reads along the plane by its own length** is asked nothing
    /// where the corner is under half a turn and its other edge is off the plane.
    /// Where the corner is wider it is taken along the plane's line, and its bearing
    /// is not asked. Between two such edges under half a turn apart it stands where
    /// its bearing says. Red where the sweep is asked for the first, the bearing for
    /// the second, or the edges are taken for the line in the third.
    #[test]
    fn a_short_edge_in_the_plane_is_read_by_the_turn_and_then_its_bearing() {
        use PlaneSide::{Above, Below, On};
        let (short, off) = (EdgeSide::Held(On), EdgeSide::Off);
        for side in [Side::Above, Side::Below] {
            for edges in [[short, off(side)], [off(side), short]] {
                let got = sides_passed(
                    edges,
                    || Err("how the face stands"),
                    |_| Err("its bearing"),
                    |_| Err("its sweep"),
                    || Ok(CornerTurn::Convex),
                );
                assert_eq!(got, Ok(vec![]), "{edges:?}");
            }
        }
        let wide = sides_passed(
            [off(Side::Below), short],
            || Ok(CornerStand::Across),
            |_| Err("its bearing"),
            |_| Ok(Way::Rises),
            || Ok(CornerTurn::Reflex),
        );
        assert_eq!(
            wide,
            Ok(vec![Above]),
            "over the plane, and back to its own edge"
        );
        // The next edge stands over the plane at the corner's reach and its own under
        // it, where a quarter turn from either is outside the corner.
        let narrow = sides_passed::<()>(
            [short, short],
            || Ok(CornerStand::Across),
            |end| {
                Ok(match end {
                    End::Out => Sign::Positive,
                    End::Back => Sign::Negative,
                })
            },
            |end| {
                Ok(match end {
                    End::Out => Way::Falls,
                    End::Back => Way::Rises,
                })
            },
            || Ok(CornerTurn::Convex),
        );
        assert_eq!(narrow, Ok(vec![Below, Above]), "once across the line");
    }

    /// **How far a corner turns, for edges on one side of the plane**, is its
    /// own turn, and one in a straight line to the band is over half a turn
    /// where it goes to the other side past its first edge.
    #[test]
    fn a_straight_corner_is_as_wide_as_the_side_it_goes_to_says() {
        use PlaneSide::{Above, Below};
        let straight = CornerTurn::Straight;
        for (side, way, want) in [
            (Above, Way::Rises, Width::Under),
            (Above, Way::Falls, Width::Over),
            (Below, Way::Falls, Width::Under),
            (Below, Way::Rises, Width::Over),
        ] {
            let got = corner_width::<()>(straight, side, || Ok(way));
            assert_eq!(got, Ok(want), "{side:?}, {way:?}");
        }
        for (turn, want) in [
            (CornerTurn::Convex, Width::Under),
            (CornerTurn::Reflex, Width::Over),
            (CornerTurn::Whole, Width::Over),
        ] {
            let got = corner_width(turn, Above, || Err("a turn that says it asks no side"));
            assert_eq!(got, Ok(want), "{turn:?}");
        }
    }

    /// **A corner whose face lies along the plane** passes the one side that
    /// the face leaves to, and none where it lies in it. One whose face crosses
    /// it along two lines changes sides at each of their rays.
    #[test]
    fn a_corner_along_the_plane_passes_the_side_its_face_leaves_to() {
        use PlaneSide::{Above, Below, On};
        let read = |edges, stand| {
            sides_passed::<()>(
                edges,
                || Ok(stand),
                |_| Ok(Sign::Zero),
                |_| Ok(Way::Falls),
                || Ok(CornerTurn::Convex),
            )
        };
        let lines = |inside| CornerStand::Lines {
            from: Below,
            inside,
        };
        let rows = [
            ([Below, Below], lines(0), vec![]),
            ([Above, Below], lines(1), vec![]),
            ([Below, Below], lines(2), vec![Above]),
            ([On, On], CornerStand::Along(Above), vec![Above]),
            ([Above, On], CornerStand::Along(Above), vec![]),
            ([Below, Below], CornerStand::Along(Above), vec![Above]),
            ([On, On], CornerStand::Along(On), vec![]),
        ];
        for (edges, stand, want) in rows {
            let got = read(edges.map(EdgeSide::Held), stand);
            assert_eq!(got, Ok(want), "{edges:?} {stand:?}");
        }
    }

    /// **A horn passes no side**, whichever sides its two edges bend to along
    /// their one ray. Red where it is given the side that the ray's far side is on.
    #[test]
    fn a_horn_passes_no_side() {
        use PlaneSide::{Above, Below, On};
        for own in [Above, Below, On] {
            for next in [Above, Below, On] {
                for way in [Way::Falls, Way::Rises] {
                    let got = sides_passed::<()>(
                        [own, next].map(EdgeSide::Held),
                        || Ok(CornerStand::Across),
                        |_| Ok(Sign::Zero),
                        |_| Ok(way),
                        || Ok(CornerTurn::Convex),
                    );
                    assert_eq!(got, Ok(vec![]), "{own:?} back to {next:?}, {way:?}");
                }
            }
        }
    }
}
