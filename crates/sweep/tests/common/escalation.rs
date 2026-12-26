//! An in-band escalation, read by its margin.

/// The escalation `got` stops on, read on `predicate`, as its margin to
/// three figures and its band (`"1.397e-6 in Band { .. }"`). `None`
/// where `got` is anything else: another error or predicate, or a margin
/// that is no number strictly inside its band (an `Invalid` one, an
/// enclosure), so a pin on this reading is red on a poisoned charge.
pub fn in_band_on<T>(
    got: &Result<T, topo::BooleanError>,
    predicate: geom_core::Predicate,
) -> Option<String> {
    let (_, diag) = got.as_ref().err()?.escalated()?;
    if diag.predicate != Some(predicate) {
        return None;
    }
    match diag.margin.diagnostic_f64_for_error_text() {
        geom_core::ErrorTextReading::Value(m)
            if diag.band.zero() < m.abs() && m.abs() < diag.band.escalate() =>
        {
            Some(format!("{m:.3e} in {:?}", diag.band))
        }
        _ => None,
    }
}

/// Whether `got` stops on an escalation read on `predicate` whose margin is
/// a lower bound inside its band, with no upper one: a charge at a bound,
/// not shown past the band. `false` for anything else, a poisoned margin
/// among them.
pub fn bounded_from_in_band_on<T>(
    got: &Result<T, topo::BooleanError>,
    predicate: geom_core::Predicate,
) -> bool {
    let Some((_, diag)) = got.as_ref().err().and_then(topo::BooleanError::escalated) else {
        return false;
    };
    diag.predicate == Some(predicate)
        && matches!(
            diag.margin.diagnostic_f64_for_error_text(),
            geom_core::ErrorTextReading::Enclosure { lo, hi }
                if diag.band.zero() < lo && lo < diag.band.escalate() && hi == f64::INFINITY
        )
}
