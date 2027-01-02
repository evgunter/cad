//! **The cover census of a seam region by its faces' areas**: how many
//! times the faces that meet across shared edges on one closed surface claim
//! it under their sense bits. Every region of a torus is counted so, and one of
//! a sphere that the closed reading of its circles
//! ([`crate::props::sphere_region_cover`]) does not take. A spheroid's face can
//! be measured by its closed form but not entered, so the caller refuses its
//! region by the kind where a member has to be.

use super::super::run::{LaneStop, refinable};
use super::{
    EnteredFaceQ, LoopLift, RotationalChartQ, Run, SIDE_ROUNDS, face_cost, loop_terms,
    loop_windings, mid, pt, sphere_area, sphere_connectors, sphere_edge_area, torus_chains,
    torus_loops,
};
use crate::props::bracket::{AbsEnclosure, hi_or_refuse, lo_or_refuse};
use crate::props::curved::{RegionClaimRead, mean_width_side};
use crate::props::quad::FaceCutBounds;
use crate::props::{PropsError, SeamCover};
use geom_core::{Band, Decide, Interval, Real, Sign};

/// One face of a seam region ([`region_cover_by_area`]).
pub struct RegionMemberQ<'f> {
    /// Its sense bit.
    pub sense: bool,
    /// What its area is read from.
    pub face: RegionClaimQ<'f>,
    /// The member across each of its edges, loop by loop in the order the
    /// face holds them, by its place among the members; `None` where the
    /// edge leads off the region.
    pub across: Vec<Vec<Option<usize>>>,
}

/// **What a face's area is read from** ([`region_cover_by_area`]).
pub enum RegionClaimQ<'f> {
    /// The face as the lane entered it, read round by round.
    Entered(&'f EnteredFaceQ),
    /// A face whose closed form reads.
    Measured {
        /// Its area under its bit, enclosed.
        area: Interval,
        /// Its edges' lengths from above, loop by loop in the order the
        /// face holds them.
        lengths: Vec<f64>,
    },
}

/// One member before its rounds: what its area is read from, and its
/// boundary's edges.
struct Member<'f> {
    sense: bool,
    area: Area<'f>,
    edges: Vec<Edge>,
}

/// What a member's area is read from: its closed form's own, the lane's
/// chains on a torus's lift, or its chains on a sphere.
enum Area<'f> {
    Measured(Interval),
    Torus {
        face: &'f EnteredFaceQ,
        radii: (Interval, Interval),
        turns: Vec<[i64; 2]>,
        lifts: Vec<LoopLift>,
        connectors: Vec<[Interval; 2]>,
    },
    Sphere {
        face: &'f EnteredFaceQ,
        radius: Interval,
        turns: Vec<[i64; 2]>,
        connectors: Vec<[Interval; 1]>,
    },
}

impl Area<'_> {
    /// The face's flux about the chart's centre and its area, under its
    /// `sense` and up to whole surfaces, at `round`; the width of the flux
    /// that a later round removes is added to `removable`.
    fn at(&self, sense: bool, round: usize, removable: &mut f64) -> [Interval; 2] {
        let signed = |x: Interval| if sense { x } else { -x };
        match self {
            Self::Measured(area) => [Interval::zero(), *area],
            Self::Torus {
                face,
                radii,
                turns,
                lifts,
                connectors,
            } => {
                let [flux, area] = torus_loops(
                    &face.face.0,
                    (&face.entries, turns),
                    (lifts, connectors),
                    *radii,
                    round,
                    removable,
                )
                .iter()
                .fold([Interval::zero(); 2], |a, l| [a[0] + l[0], a[1] + l[1]]);
                [flux, signed(area)]
            }
            Self::Sphere {
                face,
                radius,
                turns,
                connectors,
            } => {
                let form = loop_terms(
                    &face.face.0,
                    &face.entries,
                    connectors,
                    removable,
                    |e, entry| {
                        let (g, rem) = sphere_edge_area(e, entry, *radius, round);
                        ([g], rem)
                    },
                )
                .iter()
                .fold(Interval::zero(), |a, [l]| a + *l);
                // Each turn a loop makes about the axis takes it past a pole.
                let turns: i64 = turns.iter().map(|&[u, _]| u).sum();
                let poles = pt(0.5) * sphere_area(*radius) * pt(super::lift_turns(turns));
                let area = signed(form) + poles;
                [*radius * area, area]
            }
        }
    }

    /// The work of a round.
    fn cost(&self, round: usize) -> usize {
        match self {
            Self::Measured(_) => 0,
            Self::Torus { face, .. } | Self::Sphere { face, .. } => {
                face_cost(&face.face.0, &face.entries, &[], round)
            }
        }
    }
}

/// An edge of a member: the member across it, and its length from above.
type Edge = (Option<usize>, Interval);

/// What the members' areas say at one round.
enum Told {
    Cover(SeamCover),
    /// Not decided; whether a narrower enclosure could decide it.
    Open {
        refinable: bool,
    },
}

/// **The cover that needs no area read** ([`region_cover_by_area`]): members
/// whose `senses` disagree claim no cover, and a face alone, or two that
/// nothing bounds, claim the surface once whatever their area, since a face
/// claims less than the whole. `None` where the areas have to say.
#[must_use]
pub fn region_cover_by_count(senses: &[bool], bounded: bool) -> Option<SeamCover> {
    // `ΣC_f = C_R + k·W` with every claim under `W`: `k + 1 ≤ n`, and one
    // fewer where `C_R` is `W`.
    let most = senses.len() - usize::from(!bounded && senses.len() > 1);
    if senses.windows(2).any(|w| w[0] != w[1]) {
        Some(SeamCover::MixedSense)
    } else if most < 2 {
        Some(SeamCover::Once)
    } else {
        None
    }
}

/// **How many times the faces of a seam region claim it**, read by their
/// areas on a closed surface of area `whole`. A member that is entered lies on
/// a ring torus or a sphere; the areas alone do not say the kind.
///
/// **What a face claims.** Its loops' Green form is its signed area under
/// its sense up to whole surfaces, whichever turns its images are stored on
/// and whether its loops wind the tube, the ring, both or neither (module
/// docs, "The lift") or pass a sphere's poles ("The sphere"), and a face's
/// area lies between none and the whole surface `W`. So the claim `C_f` is
/// that form brought into `(0, W)`. No loop on a torus, and none through both
/// poles of a sphere, says a side by itself, so a face's bit turned round
/// claims `W − C_f`, the rest of the surface.
///
/// **The count** is that of [`crate::props::sphere_region_cover`].
/// The members' half-edges agree across every edge they share, so the
/// number of claims over a point jumps by one across the region's boundary
/// and nowhere else: it is the boundary's claimed side plus a whole number
/// `k` of surfaces, `ΣC_f = C_R + k·W`, and the region is claimed `k + 1`
/// times. Nothing is assumed of the bits: a region whose faces lie beside
/// each other claims at most `W`, so `k = 0`, and any that claim more
/// overlap.
///
/// **Where it differs from that one.** The edges that the members
/// share cancel in the sum, so the sum is the boundary's own form up to
/// whole surfaces, and `C_R` is `ΣC_f` brought into `(0, W)`. The boundary is
/// never walked, so one that touches itself is counted too, and `k` is whole
/// by construction. A loop of circles on a sphere says its
/// own side's area with its turning, so there the boundary's claim is a
/// second reading and the count is measured against thresholds. The last
/// step alone is one for both ([`SeamCover::claimed`]). So faces that all carry
/// the wrong bit are counted `n` times here, for `n` faces, and there once
/// more for each boundary loop past the first. Where nothing
/// bounds the region, `C_R` is `W` and `ΣC_f/W` is the count, undecided
/// unless its enclosure holds one whole number.
///
/// **What that costs.** The shared edges cancel in truth and not in the
/// enclosure: the remainder is as wide as the edges of every member that was
/// entered stand off their chart images, shared ones twice, and no later
/// round narrows that. A measured member's area is of its edges as stored,
/// and has no such width.
/// It is metered over the rim alone, so a small gap in a region with long
/// shared edges that were fitted would read in band. The edges that a body's
/// faces share on one surface are circles, whose images are read to rounding.
///
/// **Reading it.** A claim is known once the sign of the form's remainder
/// from the nearest whole count of surfaces is, metered as a mean width `2·A/P`:
/// a face's over the edges that lead off it (`RegionClaimRead::ClaimSide`),
/// and the region's over the edges that lead off that
/// (`RegionClaimRead::RegionSide`). So a slot cut through a ring reads as
/// its own width, however long the seams beside it. An edge both of whose
/// sides are one face bounds nothing.
///
/// **What is too thin to have a side**:
///
/// - A face claims next to nothing or all but the whole, and is left out:
///   the region is the one that the others form, bounded by what they
///   shared with it. Fewer than two that read say nothing. A face that does
///   claim all but a sliver, beside two others, is therefore an overlap
///   this does not see: by its area it is a sound body's sliver
///   (`work/scalar/a-torus-face-too-thin-to-have-a-side-has-its-bit-held-by-its-edges-alone.md`).
/// - A gap in the band or under it leaves the region's own side open, so the
///   cover is [`SeamCover::Unresolved`], and a sound body whose faces leave
///   such a gap is refused for it. A mean width over a long rim is under the
///   band beside a real hole, so it never says that there is no gap.
///
/// **A rim with nothing between its sides.** A keel whose apex only touches
/// the surface along a curve parts the faces there, and its two rims are one
/// curve. Where the whole rim runs back along itself (`rim_closes`), the
/// region is the whole surface: `C_R` is `W` and `ΣC_f/W` is the count, as where
/// nothing bounds it. It is read so where every face has a side, since a face
/// left out could be what turned faces overlap on.
///
/// Such a count is given only where it tells the bits. `n` faces that claim
/// the surface `k` times claim it `n − k` times with every bit turned, so two
/// that close it claim it once either way, and are left
/// [`SeamCover::Unresolved`], right or turned, since no other check is sure to
/// see the turned ones
/// (`work/scalar/two-torus-faces-that-close-across-a-touching-rim-are-refused.md`).
/// Three or more claim it at least twice when turned.
///
/// `rim_closes` says whether every edge that leads off the region runs, within
/// the band and end to end, along others of them the other way. It is asked
/// at most once, and only where the areas leave the region's side open: a rim
/// that closes bounds no more than the band's width.
///
/// **Which reader gives the area.** Where the closed form reads a face, its
/// area is the claim: it is what the face's volume is measured by, and over a
/// box it closes the face's loops by its symbols, where the lane has their
/// chart images alone and may not close them. So no region is refused because
/// a face that is measured could not be entered.
///
/// Like the count of circles it reads areas, so faces that overlap and still
/// claim no more than the whole between them pass.
///
/// **Loops that wind both channels** are read by the same form, and no body
/// has one today: the plane that touches a donut in two places, whose
/// section is two such circles, is refused by the Booleans
/// (`GermSectionUnbuilt`, for a section whose carry is not minted at a
/// tangency). Whoever builds that section owes a row here.
///
/// # Errors
///
/// [`PropsError::QuadratureUnsupported`] for a face entered on a cylinder, and
/// for one whose `across` is not edge for edge its own; the lane's refusals
/// of a loop's windings; a predicate's refusal that is no reading in band.
pub fn region_cover_by_area<T: Decide>(
    whole: Interval,
    members: &[RegionMemberQ<'_>],
    rim_closes: &dyn Fn() -> bool,
    band: Band,
) -> Result<SeamCover, PropsError> {
    let senses: Vec<bool> = members.iter().map(|m| m.sense).collect();
    let bounded = members
        .iter()
        .flat_map(|m| m.across.iter().flatten())
        .any(Option::is_none);
    if members.is_empty() {
        return Err(PropsError::DegenerateFace);
    }
    if let Some(cover) = region_cover_by_count(&senses, bounded) {
        return Ok(cover);
    }
    let read: Vec<Member<'_>> = members
        .iter()
        .map(|RegionMemberQ { sense, face, across }| {
            let (area, own): (_, Vec<f64>) = match face {
                RegionClaimQ::Measured { area, lengths } => {
                    (Area::Measured(*area), lengths.clone())
                }
                RegionClaimQ::Entered(face) => {
                    let (turns, counts) = loop_windings::<T>(&face.face.0, &face.entries, band)?;
                    let chain = (face.entries.as_slice(), counts.as_slice());
                    let chains = match face.face.0.chart {
                        RotationalChartQ::Torus { major, minor, .. } => {
                            let radii = (major, minor);
                            let (lifts, connectors) =
                                torus_chains(&face.face.0, chain, band, radii)?;
                            Area::Torus {
                                face,
                                radii,
                                turns,
                                lifts,
                                connectors,
                            }
                        }
                        RotationalChartQ::Sphere { radius, .. } => Area::Sphere {
                            connectors: sphere_connectors(&face.face.0, chain, band, radius),
                            face,
                            radius,
                            turns,
                        },
                        RotationalChartQ::Cylinder { .. }
                        | RotationalChartQ::EllipticCylinder { .. } => {
                            return Err(PropsError::QuadratureUnsupported {
                                what: "a cover census asked of a face on a chart that does not close",
                            });
                        }
                    };
                    let own = face.entries.iter().flatten().map(|e| e.length);
                    (chains, own.collect())
                }
            };
            let beside: Vec<Option<usize>> = across.iter().flatten().copied().collect();
            if own.len() != beside.len() {
                return Err(PropsError::QuadratureUnsupported {
                    what: "a cover census over a face whose neighbours are not its edges'",
                });
            }
            Ok(Member {
                sense: *sense,
                area,
                edges: beside.into_iter().zip(own.into_iter().map(pt)).collect(),
            })
        })
        .collect::<Result<_, PropsError>>()?;
    let cost = |round: usize| -> usize { read.iter().map(|m| m.area.cost(round)).sum() };
    let closes = core::cell::LazyCell::new(rim_closes);
    let mut run = Run::enter(SIDE_ROUNDS, &cost);
    let mut round = run.first();
    loop {
        let mut removable = 0.0_f64;
        // Each member's area under its bit, and the run's end as the areas
        // stand; the claims are read off each in `told`.
        let mut bounds = FaceCutBounds {
            flux: Interval::zero(),
            area: Interval::zero(),
        };
        let mut areas: Vec<(Interval, &[Edge])> = Vec::with_capacity(read.len());
        for m in &read {
            let [flux, area] = m.area.at(m.sense, round, &mut removable);
            bounds.flux = bounds.flux + flux;
            bounds.area = bounds.area + area.abs_enclosure();
            areas.push((area, m.edges.as_slice()));
        }
        let stop = run.stop(round, bounds, removable);
        // question-mark: not-a-search — a reading in band is open, and the next round's; what is
        // refused here is none that a narrower enclosure answers.
        match told(&areas, whole, &|| *closes, band)? {
            Told::Cover(cover) => return Ok(cover),
            Told::Open { refinable: true } if stop == LaneStop::Refinable => round += 1,
            Told::Open { .. } => return Ok(SeamCover::Unresolved),
        }
    }
}

/// What the members' `areas` under their sense, each with its edges, say of
/// the cover of a surface of area `whole`, `closes` whether their rim runs back
/// along itself ([`region_cover_by_area`]).
fn told(
    areas: &[(Interval, &[Edge])],
    whole: Interval,
    closes: &dyn Fn() -> bool,
    band: Band,
) -> Result<Told, PropsError> {
    let mut narrows = false;
    // The nearest whole count of surfaces to an area, and which side of it the
    // area lies, as a width over the boundary's `length`: `Zero` where it is
    // whole surfaces, `None` in band.
    let mut side = |name, area: Interval, length| {
        let count = (mid(area) / mid(whole)).round();
        let rest = area - pt(count) * whole;
        match mean_width_side(name, (rest, length), band) {
            Ok(side) => Ok((count, Some((side, rest)))),
            Err(PropsError::Escalated { cause, .. }) => {
                narrows |= refinable(&cause);
                Ok((count, None))
            }
            Err(other) => Err(other),
        }
    };
    let length = |bounds: &dyn Fn(usize, Option<usize>) -> bool| {
        areas
            .iter()
            .enumerate()
            .flat_map(|(i, (_, edges))| edges.iter().map(move |&(across, own)| (i, across, own)))
            .filter(|&(i, across, _)| bounds(i, across))
            .fold(None, |sum: Option<Interval>, (_, _, own)| {
                Some(sum.map_or(own, |sum| sum + own))
            })
    };
    let mut claims: Vec<Option<Interval>> = Vec::with_capacity(areas.len());
    for (i, &(area, _)) in areas.iter().enumerate() {
        let rim = length(&|of, across| of == i && across != Some(i));
        let (_, side) = match rim {
            Some(rim) => side(RegionClaimRead::ClaimSide, area, rim)?,
            // A face that nothing bounds is the whole surface.
            None => (1.0, None),
        };
        claims.push(side.and_then(|(side, rest)| match side {
            Sign::Negative => Some(rest + whole),
            Sign::Zero => None,
            Sign::Positive => Some(rest),
        }));
    }
    let reads = |i: usize| claims.get(i).copied().flatten();
    if claims.iter().flatten().count() >= 2 {
        let sum = claims
            .iter()
            .flatten()
            .fold(Interval::zero(), |sum, &claim| sum + claim);
        let rim = length(&|of, across| reads(of).is_some() && across.and_then(reads).is_none());
        let times = match rim {
            Some(rim) => match side(RegionClaimRead::RegionSide, sum, rim)? {
                (count, Some((Sign::Negative, _))) => Some(count),
                (count, Some((Sign::Positive, _))) => Some(count + 1.0),
                // The areas leave the side open, and the rim itself says
                // whether there is one. A rim closes within the band, so the
                // sum is near a whole count and need not hold one; an
                // enclosure too wide to say which it is near says nothing.
                (count, Some((Sign::Zero, _)) | None) => {
                    let times = sum / whole;
                    let one = [lo_or_refuse(times), hi_or_refuse(times)];
                    let nearest = one.iter().all(|end| end.round() == count);
                    // With every bit turned, each claim is the rest of the
                    // surface. Where both ways are once, the count does not say
                    // which way the bits are.
                    let turned = areas.len() as f64 - count;
                    let tells = count != 1.0 || turned != 1.0;
                    let read = nearest && tells && claims.iter().all(Option::is_some);
                    (read && closes()).then_some(count)
                }
            },
            // Nothing says a side, so the sum has to hold one whole count.
            None => {
                let count = sum / whole;
                let (from, to) = (lo_or_refuse(count).ceil(), hi_or_refuse(count).floor());
                narrows |= from < to;
                (from == to).then_some(from)
            }
        };
        if let Some(cover) = times.map(|times| SeamCover::claimed(count_of(times, areas.len()))) {
            return Ok(Told::Cover(cover));
        }
    }
    Ok(Told::Open { refinable: narrows })
}

/// A whole `times` as the count it is: `members` faces claim a region at
/// most once each.
fn count_of(times: f64, members: usize) -> usize {
    (1..members).filter(|&n| n as f64 <= times - 0.5).count() + 1
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use geom_core::Tol;

    /// A torus of area 100 m², every edge 10 m long.
    const WHOLE: f64 = 100.0;

    /// What a region of faces of these signed areas says, and with every bit
    /// turned: each face shares an edge with each other, and has one that
    /// leads off the region where `bounded`.
    fn cover(areas: &[f64], bounded: bool) -> [Option<SeamCover>; 2] {
        cover_with(areas, bounded, false)
    }

    /// [`cover`], the rim running back along itself where it `closes`.
    fn cover_with(areas: &[f64], bounded: bool, closes: bool) -> [Option<SeamCover>; 2] {
        let edges: Vec<Vec<Edge>> = (0..areas.len())
            .map(|i| {
                let others = (0..areas.len()).filter(|&j| j != i).map(Some);
                let off = bounded.then_some(None);
                others.chain(off).map(|a| (a, pt(10.0))).collect()
            })
            .collect();
        both(areas, &edges, closes)
    }

    fn both(areas: &[f64], edges: &[Vec<Edge>], closes: bool) -> [Option<SeamCover>; 2] {
        let band = Band::linear(Tol::witness()).unwrap();
        [1.0, -1.0].map(|bit| {
            let areas: Vec<(Interval, &[Edge])> = areas
                .iter()
                .zip(edges)
                .map(|(&a, e)| (pt(bit * a), e.as_slice()))
                .collect();
            match told(&areas, pt(WHOLE), &|| closes, band).unwrap() {
                Told::Cover(cover) => Some(cover),
                Told::Open { .. } => None,
            }
        })
    }

    /// An area whose mean width, `2·A/P`, lies in the band over the 20 m or
    /// 30 m that a rim of these is.
    fn thin() -> f64 {
        60.0 * Tol::witness().eps()
    }

    fn told_apart(times: usize) -> [Option<SeamCover>; 2] {
        [Some(SeamCover::Once), Some(SeamCover::Over { times })]
    }

    /// The count is every member's where something bounds the region, and
    /// one fewer where nothing does.
    #[test]
    fn turned_faces_claim_the_torus_once_each() {
        assert_eq!(cover(&[30.0, 40.0], true), told_apart(2));
        assert_eq!(cover(&[30.0, 40.0, 5.0], true), told_apart(3));
        assert_eq!(cover(&[30.0, 40.0, 30.0], false), told_apart(2));
    }

    /// Faces that wrap the torus twice claim it twice, though no bits of
    /// theirs overlap nowhere.
    #[test]
    fn faces_that_wrap_the_torus_twice_claim_it_twice() {
        let six = [40.0, 40.0, 40.0, 30.0, 25.0, 25.0];
        for areas in [&[40.0; 5][..], &six, &[25.0; 8]] {
            let over = |times| Some(SeamCover::Over { times });
            let turned = over(areas.len() - 2);
            assert_eq!(cover(areas, false), [over(2), turned], "{areas:?}");
        }
    }

    /// Reviewer's probe: three faces of 40, 40 and 50 of 100 claim the surface
    /// twice. The third is read wide, and a later round would narrow it.
    #[test]
    fn review_a_wide_face_is_left_out_of_the_count() {
        let band = Band::linear(Tol::witness()).unwrap();
        let edges: Vec<Vec<Edge>> = (0..3)
            .map(|i| (0..3).filter(|&j| j != i).map(Some).chain([None]).map(|a| (a, pt(10.0))).collect())
            .collect();
        for wide in [0.5, 20.0, 49.0, 51.0, 60.0, 200.0] {
            let ends = [(39.5, 40.5), (39.5, 40.5), (50.0 - wide, 50.0 + wide)];
            let areas: Vec<(Interval, &[Edge])> = ends.iter().zip(&edges)
                .map(|(&(lo, hi), e)| (Interval::from_bounds(lo, hi), e.as_slice())).collect();
            let said = match told(&areas, pt(WHOLE), &|| false, band).unwrap() {
                Told::Cover(c) => format!("{c:?}"),
                Told::Open { refinable } => format!("open, refinable {refinable}"),
            };
            println!("third face 50 ± {wide}: {said}");
        }
    }

    /// A face's area is read up to whole tori, on whichever turns its images
    /// are stored: a band between two loops that wind reads so.
    #[test]
    fn a_claim_is_the_same_on_any_turn() {
        for turns in [-2.0, -1.0, 1.0, 3.0] {
            let areas = [30.0 + turns * WHOLE, 40.0 - WHOLE];
            assert_eq!(cover(&areas, true), told_apart(2), "{turns}");
        }
    }

    /// A slot across a ring's two faces reads as its own width: its edges are
    /// short, and the seams beside it, far longer, bound nothing.
    #[test]
    fn a_slot_reads_as_its_own_width() {
        let eps = Tol::witness().eps();
        let long = 1.0 / eps;
        let edges = |i: usize| vec![(Some(1 - i), pt(long)), (None, pt(1.0))];
        let slot = |width: f64| {
            let half = 0.5 * (WHOLE * long - width);
            let band = Band::linear(Tol::witness()).unwrap();
            [1.0, -1.0].map(|bit| {
                let [a, b] = [edges(0), edges(1)];
                let areas = [(pt(bit * half), &a[..]), (pt(bit * half), &b[..])];
                match told(&areas, pt(WHOLE * long), &|| false, band).unwrap() {
                    Told::Cover(cover) => Some(cover),
                    Told::Open { .. } => None,
                }
            })
        };
        assert_eq!(slot(1.0), told_apart(2));
    }

    /// A small face is metered over its own rim, and not over a neighbour's
    /// however long: it reads, and counts. Metered over the last face's it
    /// would be thin and left out, and two would be counted for three.
    #[test]
    fn a_small_face_reads_over_its_own_rim() {
        let long = 1.0 / Tol::witness().eps();
        let edges = [
            vec![(Some(1), pt(1.0)), (Some(2), pt(1.0)), (None, pt(1.0))],
            vec![(Some(0), pt(1.0)), (None, pt(1.0))],
            vec![(Some(0), pt(1.0)), (None, pt(long))],
        ];
        assert_eq!(both(&[30.0, 1.0, 40.0], &edges, false), told_apart(3));
    }

    /// A face too thin to have a side is left out, and two others say,
    /// whichever sign its area has.
    #[test]
    fn a_thin_face_is_left_to_the_others() {
        for thin in [thin(), -thin(), 0.0] {
            assert_eq!(cover(&[30.0, 40.0, thin], true), told_apart(2), "{thin}");
        }
    }

    /// A face with a side beside one with none says nothing.
    #[test]
    fn one_face_beside_a_thin_one_is_undecided() {
        assert_eq!(cover(&[60.0, thin()], true), [None, None]);
    }

    /// Faces that leave a gap in band are undecided, and so
    /// are those that a thin face alone parts.
    #[test]
    fn a_thin_gap_is_undecided() {
        assert_eq!(cover(&[60.0, 40.0 - thin()], true), [None, None]);
        assert_eq!(cover(&[60.0, 20.0, 20.0 - thin()], true), [None, None]);
        assert_eq!(cover(&[60.0, 40.0 - thin(), thin()], false), [None, None]);
    }

    /// A gap or an overlap in the band or under it leaves the count open
    /// where the rim does not run back along itself, whichever way the bits
    /// are: turned, two faces beside a small hole claim the torus twice, and
    /// their areas read as once.
    #[test]
    fn a_gap_too_thin_to_read_is_undecided_beside_an_open_rim() {
        for gap in [0.0, 0.1, -0.1, 1.0].map(|by| by * thin()) {
            for faces in [&[60.0][..], &[60.0, 20.0], &[40.0, 30.0, 20.0]] {
                let rest = WHOLE - gap - faces.iter().sum::<f64>();
                let faces = [faces, &[rest]].concat();
                assert_eq!(cover(&faces, true), [None, None], "{faces:?}");
            }
        }
    }

    /// Three faces or more whose rim runs back along itself are the whole
    /// torus, once or, turned, one fewer than they are.
    #[test]
    fn faces_that_meet_across_their_boundary_are_the_whole_torus() {
        let cover = |areas: &[f64]| cover_with(areas, true, true);
        assert_eq!(cover(&[60.0, 20.0, 20.0]), told_apart(2));
        assert_eq!(cover(&[40.0, 30.0, 20.0, 10.0]), told_apart(3));
    }

    /// Two faces whose rim runs back along itself claim the torus once under
    /// either bit, so they are undecided. Read as once, the turned faces of a
    /// donut less a coin passed tier 3 with a wrong volume.
    #[test]
    fn two_faces_that_meet_across_their_boundary_are_undecided() {
        for a in [60.0, 50.0, 1.0] {
            for gap in [0.0, 0.1, 1.0].map(|by| by * thin()) {
                let read = cover_with(&[a, WHOLE - gap - a], true, true);
                assert_eq!(read, [None, None], "{a} {gap}");
            }
        }
    }

    /// A sum too wide to say which whole count it is near is no count, though
    /// the rim closes and each face has a side.
    #[test]
    fn a_sum_that_may_be_near_two_counts_is_undecided() {
        let band = Band::linear(Tol::witness()).unwrap();
        let read = |wide: f64| {
            let edges: Vec<Vec<Edge>> = (0..3)
                .map(|i| {
                    let others = (0..3).filter(|&j| j != i).map(Some);
                    others.chain([None]).map(|a| (a, pt(10.0))).collect()
                })
                .collect();
            let areas: Vec<(Interval, &[Edge])> = [60.0, 20.0, 20.0]
                .iter()
                .zip(&edges)
                .map(|(&a, e)| (pt(a) + Interval::from_bounds(-wide, wide), e.as_slice()))
                .collect();
            match told(&areas, pt(WHOLE), &|| true, band).unwrap() {
                Told::Cover(cover) => Some(cover),
                Told::Open { .. } => None,
            }
        };
        assert_eq!(read(1.0), Some(SeamCover::Once));
        assert_eq!(read(18.0), None);
    }

    /// Turned, these claim the torus twice, and once without the face left
    /// out, so they stay undecided though their rim closes.
    #[test]
    fn a_face_left_out_leaves_a_closed_cover_undecided() {
        for bounded in [false, true] {
            let read = cover_with(&[60.0, 40.0, 0.0], bounded, true);
            assert_eq!(read, [None, None], "{bounded}");
        }
    }

    /// Bits that disagree claim no cover, and two faces that nothing bounds
    /// claim the torus once under either bit.
    #[test]
    fn a_cover_told_by_the_bits_alone() {
        use SeamCover::{MixedSense, Once};
        assert_eq!(
            region_cover_by_count(&[true, false], true),
            Some(MixedSense)
        );
        assert_eq!(region_cover_by_count(&[false, false], false), Some(Once));
        assert_eq!(region_cover_by_count(&[true], true), Some(Once));
        assert_eq!(region_cover_by_count(&[true], false), Some(Once));
        assert_eq!(region_cover_by_count(&[true, true], true), None);
        assert_eq!(region_cover_by_count(&[true; 3], false), None);
    }

    /// A face whose neighbours are not edge for edge its own is refused, since
    /// its rim would be metered over other edges. No body's face is: the caller
    /// reads both off one walk of its loops.
    #[test]
    fn neighbours_that_are_not_a_faces_edges_refuse() {
        let band = Band::linear(Tol::witness()).unwrap();
        let read = |edges: usize| {
            let members = [0, 1].map(|i| RegionMemberQ {
                sense: true,
                face: RegionClaimQ::Measured {
                    area: pt(30.0),
                    lengths: vec![10.0; if i == 0 { edges } else { 2 }],
                },
                across: vec![vec![Some(1 - i), None]],
            });
            region_cover_by_area::<f64>(pt(WHOLE), &members, &|| false, band)
        };
        assert_eq!(read(2), Ok(SeamCover::Once));
        for edges in [1, 3] {
            assert!(
                matches!(read(edges), Err(PropsError::QuadratureUnsupported { .. })),
                "{edges}"
            );
        }
    }
}
