//! Review probe: the search before the change, and a switch between the two.
//! `P7=old` runs it alone; `P7=both` runs both and appends a line to the
//! file `P7_LOG` names where they differ, and at every tenth call a count.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, dead_code, missing_docs)]
use super::*;
use core::cell::Cell;
thread_local! { pub(super) static MODE: Cell<u8> = const { Cell::new(255) }; pub(super) static CALLS: Cell<usize> = const { Cell::new(0) }; }
pub(super) fn mode() -> u8 {
    let m = MODE.with(Cell::get);
    if m != 255 { return m; }
    let m = match std::env::var("P7").as_deref() { Ok("old") => 1, Ok("both") => 2, _ => 0 };
    MODE.with(|c| c.set(m));
    m
}
pub(super) fn say(line: &str) {
    use std::io::Write as _;
    if let Ok(p) = std::env::var("P7_LOG") {
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap();
        let _ = f.write_all(line.as_bytes());
    }
}
pub(super) fn old_proved<V: Decide<Value = V>>(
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

/// The mutant `P7_M` names, 0 for none.
pub(super) fn mutant() -> u8 {
    static M: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("P7_M").ok().and_then(|x| x.parse().ok()).unwrap_or(0))
}
