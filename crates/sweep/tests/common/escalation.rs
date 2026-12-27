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

/// The escalation `got` stops on, read on `predicate`, as the floor of a
/// margin that is a lower bound (`"≥ 1.471e-6 in Band { .. }"`): an
/// enclosure open above, its floor strictly inside its band. Such a
/// margin is a charge entered as the bound it is, which says the shown
/// side and no more (`Margin::lower_bound`, PR 11189). `None` where
/// `got` is anything else, a number among them: a pin on this reading
/// is red if the charge stops being a bound.
pub fn lower_bound_in_band_on<T>(
    got: &Result<T, topo::BooleanError>,
    predicate: geom_core::Predicate,
) -> Option<String> {
    let (_, diag) = got.as_ref().err()?.escalated()?;
    if diag.predicate != Some(predicate) {
        return None;
    }
    match diag.margin.diagnostic_f64_for_error_text() {
        geom_core::ErrorTextReading::Enclosure { lo, hi }
            if hi == f64::INFINITY && diag.band.zero() < lo && lo < diag.band.escalate() =>
        {
            Some(format!("≥ {lo:.3e} in {:?}", diag.band))
        }
        _ => None,
    }
}
