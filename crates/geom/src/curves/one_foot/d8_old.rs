//! Review probe (d8): main's search, kept in every build of this branch. Not for merge.
use super::*;

/// Whether `D8_OLD` asks for main's search at run time.
pub fn asked() -> bool {
    static OLD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OLD.get_or_init(|| std::env::var_os("D8_OLD").is_some())
}

/// main's `proved` at f4e1aa9ab2, verbatim.
pub fn old_proved<V: Decide<Value = V>>(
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

