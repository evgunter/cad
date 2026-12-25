//! **The cover census of a torus's seam region**: how many times the
//! faces that meet across shared edges on one ring torus claim it under
//! their sense bits. The sphere's is
//! [`crate::props::sphere_region_cover`].

use super::super::run::{LaneStop, refinable};
use super::{
    EnteredFaceQ, LoopLift, RotationalChartQ, Run, SIDE_ROUNDS, face_cost, loop_length,
    loop_windings, mid, pt, torus_chains, torus_loops, torus_whole,
};
use crate::props::bracket::AbsEnclosure;
use crate::props::curved::{TorusFaceRead, mean_width_side};
use crate::props::quad::FaceCutBounds;
use crate::props::{PropsError, SeamCover};
use geom_core::{Band, Decide, Interval, Real, Sign};

/// One member before its rounds: its chains on the chart's lift, and its
/// boundary's length from above.
struct Member<'f> {
    face: &'f EnteredFaceQ,
    turns: Vec<[i64; 2]>,
    lifts: Vec<LoopLift>,
    connectors: Vec<[Interval; 2]>,
    length: Interval,
}

/// What the members' areas say at one round.
enum Told {
    Cover(SeamCover),
    /// Not decided; whether a narrower enclosure could decide it.
    Open {
        refinable: bool,
    },
}

/// How many times `members` faces claim their region with every bit turned
/// round ([`torus_region_cover`], "The count").
fn turned_times(members: usize, bounded: bool) -> usize {
    if bounded {
        members
    } else {
        members.saturating_sub(1)
    }
}

/// **The cover that needs no area read** ([`torus_region_cover`]): members
/// whose `senses` disagree claim no cover, and one that every bit turned
/// round claims once too is claimed once: a face alone, or two that nothing
/// bounds. `None` where the areas have to say.
#[must_use]
pub fn torus_cover_by_count(senses: &[bool], bounded: bool) -> Option<SeamCover> {
    if senses.windows(2).any(|w| w[0] != w[1]) {
        Some(SeamCover::MixedSense)
    } else if turned_times(senses.len(), bounded) < 2 || senses.len() < 2 {
        Some(SeamCover::Once)
    } else {
        None
    }
}

/// **How many times the faces of a torus's seam region claim it.** Each of
/// `members` is a face's sense bit with the face as the lane entered it;
/// `bounded` says whether some edge of theirs leads off the torus.
///
/// **What a face claims.** Its loops' Green form is its signed area under
/// its sense up to whole tori, whichever turns its images are stored on
/// and whether its loops wind the tube, the ring, both or neither (module
/// docs, "The lift"), and a face's area lies between none and the whole
/// torus `W`. So the claim `C_f` is that form brought into `(0, W)`. No
/// loop on a torus says a side by itself: the chart is closed both ways and
/// has no singular point, so a face's bit turned round claims `W − C_f`, the
/// rest of the torus, which is as good a face.
///
/// **The count.** The members' half-edges agree across every edge they
/// share, so the number of claims over a point jumps by one across the
/// region's boundary and nowhere else. Take the bits under which the `n`
/// members overlap nowhere, and let them cover `A_R ≤ W`:
///
/// - under those bits they claim `ΣC_f = A_R ≤ W`: once;
/// - with every bit turned round they claim `Σ(W − A_f) = n·W − A_R`. Off
///   the region lies one claim of each member, and on it one fewer: `n`
///   times where something bounds the region, and `n − 1` where nothing
///   does (`A_R = W`).
///
/// It is the sphere's count `Σχ_f − χ_R + 1` with the closed surface's own
/// `χ = 0` in the place of its `2`: there a face's complement is a face with
/// `2 − χ_f`, and here the count is of faces alone. So two faces that close
/// the torus claim it once under either bit, and a body of them turned
/// inside out is the volume checks'.
///
/// **Reading it.** A claim is known once the sign of the area's remainder
/// from the nearest whole count of tori is, metered as the face's mean
/// width `2·A/P` (`TorusFaceRead::ClaimSide`). A face too thin for that
/// claims next to nothing or all but the whole, and is left out: the `d`
/// faces that read overlap nowhere under the true bits either, so they
/// claim at most `W`, and at least `(d − 1)·W` with every bit turned. The
/// sum is read against `d·W/2`, between the two (`TorusFaceRead::RegionCover`,
/// a mean width over their boundaries). Of three or more it stands half a
/// torus or more clear. Of two it stands as far as the area they leave
/// uncovered. Fewer than two that read say nothing.
///
/// [`SeamCover::Unresolved`] is therefore a region whose thin faces, or
/// whose thin gap, are what would tell its side. **A sound body is refused
/// for it**: one large face beside one sliver claims a torus and next to
/// nothing under either bit, and no area tells the two apart.
///
/// **Loops that wind both channels** are read by the same form, and no body
/// has one today: the plane that touches a donut in two places, whose
/// section is two such circles, is refused by the Booleans
/// (`GermSectionUnbuilt`, for a section whose carry is not minted at a
/// tangency). Whoever builds that section owes a row here.
///
/// # Errors
///
/// [`PropsError::QuadratureUnsupported`] for a face on another chart; the
/// lane's refusals of a loop's windings; a predicate's refusal that is no
/// reading in band.
pub fn torus_region_cover<T: Decide>(
    members: &[(bool, &EnteredFaceQ)],
    bounded: bool,
    band: Band,
) -> Result<SeamCover, PropsError> {
    let senses: Vec<bool> = members.iter().map(|&(s, _)| s).collect();
    if let Some(cover) = torus_cover_by_count(&senses, bounded) {
        return Ok(cover);
    }
    let Some(&(sense, first)) = members.first() else {
        return Err(PropsError::DegenerateFace);
    };
    let times = turned_times(members.len(), bounded);
    let RotationalChartQ::Torus { major, minor, .. } = first.face.0.chart else {
        return Err(PropsError::QuadratureUnsupported {
            what: "a torus's cover census asked of a face on another chart",
        });
    };
    let radii = (major, minor);
    let read: Vec<Member<'_>> = members
        .iter()
        .map(|&(_, face)| {
            let (turns, counts) = loop_windings::<T>(&face.face.0, &face.entries, band)?;
            let (lifts, connectors) =
                torus_chains(&face.face.0, (&face.entries, &counts), band, radii)?;
            let length = face
                .entries
                .iter()
                .fold(Interval::zero(), |l, e| l + loop_length(e));
            Ok(Member {
                face,
                turns,
                lifts,
                connectors,
                length,
            })
        })
        .collect::<Result<_, PropsError>>()?;
    let cost = |round: usize| -> usize {
        read.iter()
            .map(|m| face_cost(&m.face.face.0, &m.face.entries, &[], round))
            .sum()
    };
    let [_, whole] = torus_whole(major, minor);
    let mut run = Run::enter(SIDE_ROUNDS, &cost);
    let mut round = run.first();
    loop {
        let mut removable = 0.0_f64;
        let mut sum = [Interval::zero(); 2];
        let mut areas = Vec::with_capacity(read.len());
        for m in &read {
            let own = torus_loops(
                &m.face.face.0,
                (&m.face.entries, &m.turns),
                (&m.lifts, &m.connectors),
                radii,
                round,
                &mut removable,
            )
            .iter()
            .fold([Interval::zero(); 2], |a, l| [a[0] + l[0], a[1] + l[1]]);
            sum = [sum[0] + own[0], sum[1] + own[1]];
            areas.push((if sense { own[1] } else { -own[1] }, m.length));
        }
        let bounds = FaceCutBounds {
            flux: sum[0],
            area: sum[1].abs_enclosure(),
        };
        let stop = run.stop(round, bounds, removable);
        // question-mark: not-a-search — a reading in band is open, and the next round's; what is
        // refused here is none that a narrower enclosure answers.
        match told(&areas, whole, times, band)? {
            Told::Cover(cover) => return Ok(cover),
            Told::Open { refinable: true } if stop == LaneStop::Refinable => round += 1,
            Told::Open { .. } => return Ok(SeamCover::Unresolved),
        }
    }
}

/// What the members' signed `areas`, each with its boundary's length, say
/// of the cover, `times` the count with every bit turned round
/// ([`torus_region_cover`]).
fn told(
    areas: &[(Interval, Interval)],
    whole: Interval,
    times: usize,
    band: Band,
) -> Result<Told, PropsError> {
    let mut narrows = false;
    // A reading's sign, `None` where it is in band.
    let mut sign = |name, of| match mean_width_side(name, of, band) {
        Ok(Sign::Zero) => Ok(None),
        Ok(side) => Ok(Some(side)),
        Err(PropsError::Escalated { cause, .. }) => {
            narrows |= refinable(&cause);
            Ok(None)
        }
        Err(other) => Err(other),
    };
    // The claims that read, less half a torus each.
    let (mut over, mut length, mut held) = (Interval::zero(), Interval::zero(), 0_usize);
    let half = pt(0.5) * whole;
    for &(area, own) in areas {
        let rest = area - pt((mid(area) / mid(whole)).round()) * whole;
        let claim = match sign(TorusFaceRead::ClaimSide, (rest, own))? {
            Some(Sign::Positive) => rest,
            Some(_) => rest + whole,
            None => continue,
        };
        over = over + (claim - half);
        length = length + own;
        held += 1;
    }
    if held >= 2 {
        match sign(TorusFaceRead::RegionCover, (over, length))? {
            Some(Sign::Positive) => return Ok(Told::Cover(SeamCover::Over { times })),
            Some(_) => return Ok(Told::Cover(SeamCover::Once)),
            None => {}
        }
    }
    Ok(Told::Open { refinable: narrows })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use geom_core::Tol;

    /// A torus of area 100 m², each face's boundary 10 m long.
    const WHOLE: f64 = 100.0;

    /// What faces of these signed areas say, and with every bit turned.
    fn cover(areas: &[f64], bounded: bool) -> [Option<SeamCover>; 2] {
        let band = Band::linear(Tol::witness()).unwrap();
        let times = turned_times(areas.len(), bounded);
        [1.0, -1.0].map(|bit| {
            let areas: Vec<_> = areas.iter().map(|&a| (pt(bit * a), pt(10.0))).collect();
            match told(&areas, pt(WHOLE), times, band).unwrap() {
                Told::Cover(cover) => Some(cover),
                Told::Open { .. } => None,
            }
        })
    }

    /// An area whose mean width, `2·A/P`, lies in the band.
    fn thin() -> f64 {
        15.0 * Tol::witness().eps()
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

    /// A face's area is read up to whole tori, on whichever turns its images
    /// are stored: a band between two loops that wind reads so.
    #[test]
    fn a_claim_is_the_same_on_any_turn() {
        for turns in [-2.0, -1.0, 1.0, 3.0] {
            let areas = [30.0 + turns * WHOLE, 40.0 - WHOLE];
            assert_eq!(cover(&areas, true), told_apart(2), "{turns}");
        }
    }

    /// A face too thin to have a side is settled by two others, whichever
    /// sign its area has.
    #[test]
    fn a_thin_face_is_settled_by_the_others() {
        for thin in [thin(), -thin(), 0.0] {
            assert_eq!(cover(&[30.0, 40.0, thin], true), told_apart(3), "{thin}");
        }
    }

    /// A face with a side beside one with none says nothing.
    #[test]
    fn one_face_beside_a_thin_one_is_undecided() {
        assert_eq!(cover(&[60.0, thin()], true), [None, None]);
    }

    /// Two faces that leave a gap too thin to have a side are undecided, and
    /// three are not: turned, they claim twice the torus or more.
    #[test]
    fn a_thin_gap_is_settled_by_three_faces() {
        assert_eq!(cover(&[60.0, 40.0 - thin()], true), [None, None]);
        let three = cover(&[60.0, 20.0, 20.0 - thin()], true);
        assert_eq!(three, told_apart(3));
    }

    /// Bits that disagree claim no cover, and two faces that nothing bounds
    /// claim the torus once under either bit.
    #[test]
    fn a_cover_told_by_the_bits_alone() {
        use SeamCover::{MixedSense, Once};
        assert_eq!(torus_cover_by_count(&[true, false], true), Some(MixedSense));
        assert_eq!(torus_cover_by_count(&[false, false], false), Some(Once));
        assert_eq!(torus_cover_by_count(&[true], true), Some(Once));
        assert_eq!(torus_cover_by_count(&[true, true], true), None);
        assert_eq!(torus_cover_by_count(&[true; 3], false), None);
    }
}
