//! Probe: main's chain, verbatim.
#![allow(dead_code)]
use super::*;
thread_local! {pub(super) static OLD: std::cell::Cell<bool> = const{std::cell::Cell::new(false)};}

struct LinesClosest<T: Real> {
    /// The lines' distance there.
    gap: [T; 2],
    /// Per edge, `[from its start, to its end]` along it.
    reach: [[[T; 2]; 2]; 2],
    /// The closest point on `ea`'s line.
    point: Point3<T>,
}

fn ee_lines_closest<T: Real>(ea: &EdgeGeo<T>, eb: &EdgeGeo<T>) -> LinesClosest<T> {
    let end = |e: &EdgeGeo<T>, k: usize| if k == 0 { e.p0 } else { e.p1 };
    let shared = [(0, 0), (0, 1), (1, 0), (1, 1)]
        .into_iter()
        .find(|&(i, j)| ea.points[i].is_some() && ea.points[i] == eb.points[j]);
    if let Some((i, j)) = shared {
        let exact = |x: T| [x, x];
        let reach = |k: usize, len: T| {
            if k == 0 {
                [exact(T::zero()), exact(len)]
            } else {
                [exact(len), exact(T::zero())]
            }
        };
        return LinesClosest {
            gap: exact(T::zero()),
            reach: [reach(i, ea.len), reach(j, eb.len)],
            point: end(ea, i),
        };
    }
    let (n, nn, s) = lines_frame(ea, eb);
    let ends = [
        (ea.p0, eb.p0),
        (ea.p0, eb.p1),
        (ea.p1, eb.p0),
        (ea.p1, eb.p1),
    ];
    let [lo, hi] = ends
        .into_iter()
        .map(|(p, q)| gap_from_ends(q - p, n, s))
        .reduce(both_enclose)
        .unwrap_or_else(|| unreachable!("four ends"));
    // `x`'s ends against the line of `y`: from its start, to its end.
    let reaches = |x: &EdgeGeo<T>, y: &EdgeGeo<T>| {
        let w = reach_axis(x, y, nn);
        let from = |p: Point3<T>, flip: bool| {
            let read = |q: Point3<T>| reach_from_end(q - p, w, flip, hi, s);
            both_enclose(read(y.p0), read(y.p1))
        };
        [from(x.p0, false), from(x.p1, true)]
    };
    let reach = [reaches(ea, eb), reaches(eb, ea)];
    let [from_lo, from_hi] = reach[0][0];
    LinesClosest {
        gap: [lo.max(T::zero()), hi],
        point: ea.p0 + ea.dir.get() * geom::mid_param(from_lo, from_hi),
        reach,
    }
}

pub(super) fn crossing_reading<T: Decide>(
    ea: &EdgeGeo<T>,
    eb: &EdgeGeo<T>,
    band: Band,
    errors: &mut Vec<ValidationError>,
) -> Option<Option<(Point3<T>, MarginDiag)>> {
    let closest = ee_lines_closest(ea, eb);
    let mut held = Vec::new();
    for reach in closest.reach.into_iter().flatten() {
        match span_reading(reach, band) {
            Ok(true) => {}
            Ok(false) => return Some(None),
            Err(cause) => held.push(ValidationError::CensusEscalated { cause }),
        }
    }
    match gap_reading(closest.gap, band) {
        Ok(None) => Some(None),
        Ok(Some(margin)) if held.is_empty() => Some(Some((closest.point, margin))),
        Ok(Some(_)) => {
            errors.extend(held);
            None
        }
        Err(cause) => {
            errors.extend(held);
            errors.push(ValidationError::CensusEscalated { cause });
            None
        }
    }
}

enum Enclosed {
    /// `lo` reads Positive: the quantity exceeds `Kε`.
    Above,
    /// `hi` reads Zero or Negative: the quantity is at most `ε`, with
    /// `hi`'s reading.
    AtMost(MarginDiag),
}

fn enclosure_reading<N: geom_core::Names, T: Decide>(
    [lo, hi]: [T; 2],
    straddle: N,
    band: Band,
    door: impl Fn(T) -> Result<geom_core::Decided, N::Escalation>,
) -> Result<Enclosed, N::Escalation> {
    match (door(lo), door(hi)) {
        (Ok(b), _) if b.sign == Sign::Positive => Ok(Enclosed::Above),
        (_, Ok(a)) if a.sign != Sign::Positive => Ok(Enclosed::AtMost(a.margin)),
        (Ok(b), Ok(a)) => Err(geom_core::k_stats::straddle(straddle, b, a, band)),
        (Err(cause), _) | (_, Err(cause)) => Err(cause),
    }
}

pub(crate) fn magnitude_door<N: geom_core::decision::Names, T: Decide>(
    name: N,
    band: Band,
) -> impl Fn(T) -> Result<geom_core::Decided, N::Escalation> {
    move |m| {
        geom_core::k_stats::decide_magnitude_reported(name, Margin::of(m), band).map(
            |(magnitude, margin)| geom_core::Decided {
                sign: match magnitude {
                    Magnitude::Zero => Sign::Zero,
                    Magnitude::Positive => Sign::Positive,
                },
                margin,
            },
        )
    }
}

fn span_reading<T: Decide>(reach: [T; 2], band: Band) -> Result<bool, Indeterminate> {
    let door = |m| geom_core::k_stats::decide_reported(CensusRead::EdgesSpan, Margin::of(m), band);
    enclosure_reading(reach, CensusRead::EdgesSpan, band, door)
        .map(|read| matches!(read, Enclosed::Above))
        .map_err(geom_core::decision::Escalation::erased)
}

fn gap_reading<T: Decide>(gap: [T; 2], band: Band) -> Result<Option<MarginDiag>, Indeterminate> {
    let door = magnitude_door(CensusRead::EdgesGap, band);
    enclosure_reading(gap, CensusRead::EdgesGap, band, door)
        .map(|read| match read {
            Enclosed::Above => None,
            Enclosed::AtMost(margin) => Some(margin),
        })
        .map_err(Escalation::erased)
}
