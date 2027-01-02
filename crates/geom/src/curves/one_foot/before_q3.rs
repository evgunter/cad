//! Review probe, not for merge: the bracket search before PR 11952, a run of it
//! beside the search after where `Q3_COMPARE` names a file, and the mutants
//! that `Q3_MUT` names.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, missing_docs)]
use super::*;

/// The mutant this run names, 0 none.
pub(super) fn mutant_no() -> u32 {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("Q3_MUT").ok().and_then(|x| x.parse().ok()).unwrap_or(0))
}

/// Runs both and writes a line to the file: scalar, places read, seconds,
/// whether they agree, and both where they do not.
pub(super) fn compared<V: Decide<Value = V>>(reads: &Reads<'_, V>, q: Point3<V>, t: f64, hold: Option<(f64, f64)>) -> FootSearch {
    use std::io::Write as _;
    static F: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    let Some(file) = F.get_or_init(|| std::env::var("Q3_COMPARE").ok()) else { return proved(reads, q, t, hold) };
    let k = core::cell::Cell::new(0usize);
    let jet = |s: f64| { k.set(k.get() + 1); (reads.jet)(s) };
    let counted = Reads { jet: &jet, ..*reads };
    let at = std::time::Instant::now();
    let (old, _) = detached(|| proved_before(&counted, q, t, hold));
    let (ko, so) = (k.replace(0), at.elapsed().as_secs_f64());
    let at = std::time::Instant::now();
    let new = proved(&counted, q, t, hold);
    let sn = at.elapsed().as_secs_f64();
    let same = format!("{old:?}") == format!("{new:?}");
    let kind = match old { FootSearch::Root(_) => "root", FootSearch::End(_) => "end", FootSearch::Unproved { .. } => "unproved", FootSearch::Farthest { .. } => "farthest" };
    let mut line = format!("{} {kind} same={same} old={ko} new={} sold={so:.6} snew={sn:.6}", core::any::type_name::<V>().replace(' ', ""), k.get());
    if !same { line += &format!(" DIFF t={t} hold={hold:?} old={old:?} new={new:?}"); }
    line.push('\n');
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(file).unwrap();
    f.write_all(line.as_bytes()).unwrap();
    new
}

/// `proved` as it stood at dab1a49bef, verbatim.
#[allow(clippy::all, clippy::pedantic, clippy::disallowed_methods)]
pub(super) fn proved_before<V: Decide<Value = V>>(
    reads: &Reads<'_, V>,
    q: Point3<V>,
    t: f64,
    hold: Option<(f64, f64)>,
) -> FootSearch {
    let clamp = |t: f64| hold.map_or(t, |(lo, hi)| t.clamp(lo, hi));
    let residual = |t: f64| residual_at(reads, q, t);
    let at_end = |which: HeldEnd, place: f64| {
        reads
            .end
            .map_or_else(|| residual(place), |end| along(q, end(which)).0)
    };
    if let Some(end) = held_end_proved(hold, t, &at_end) {
        return FootSearch::End(end);
    }
    // The narrowest bracket about `t` whose sign change is proved, with
    // its proof's record and whether the residual falls through it.
    let bracket_about = |t: f64| {
        let unit = 1.0 + t.abs();
        let mut half = unit.next_up() - unit;
        for _ in 0..BRACKET_TRIES {
            let (a, b) = (clamp(t - half), clamp(t + half));
            if a < b {
                let (r, record) = detached(|| {
                    prove(
                        FootRead::Bracket,
                        Margin::sign_of(residual(a) * residual(b)),
                    )
                });
                if r == Ok(Sign::Negative) {
                    let falls = prove(FootRead::Bracket, Margin::sign_of(residual(a)))
                        == Ok(Sign::Positive);
                    return Some(((a, b), record, falls));
                }
                splice_superseded(record);
            }
            half *= 2.0;
        }
        None
    };
    let Some(((a, b), record, falls)) = bracket_about(t) else {
        return FootSearch::Unproved { last: t };
    };
    if !falls {
        splice_superseded(record);
        return FootSearch::Farthest { last: t };
    }
    let refined = bisected(reads, q, (a, b));
    let ((a, b), record) = match bracket_about(refined) {
        Some(((a2, b2), record2, true)) if b2 - a2 < b - a => {
            splice_superseded(record);
            ((a2, b2), record2)
        }
        Some((_, record2, _)) => {
            splice_superseded(record2);
            ((a, b), record)
        }
        None => ((a, b), record),
    };
    splice(record);
    enclosed(reads, refined, (a, b), (Posed::Proved, f64::NAN))
}

