
/// MEASUREMENT ONLY: the embedding question asked of every solid of a
/// body at rest, printed, never acted on.
pub(crate) fn tmp_gate<
    T: geom_core::Certifies + CertifiedBounds + crate::props::AtRestPolicy + geom_brep::ScalarLanes,
>(
    of: &crate::Geometric<'_, T>,
    band: Band,
    door: &str,
) {
    let body = of.body();
    let scalar = std::any::type_name::<T>()
        .rsplit("::")
        .next()
        .unwrap_or("?")
        .to_string();
    let test = std::thread::current().name().unwrap_or("?").to_string();
    for (solid, _) in body.solids() {
        let faces = body.faces_of_solid(solid).unwrap_or_default();
        if faces.is_empty() {
            continue;
        }
        let r = embedded(
            of,
            faces.clone(),
            band,
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 1 << 16,
            },
        );
        eprintln!(
            "TMPGATE test={test} door={door} {scalar} solid={solid:?} faces={} verdict={:?} receipt={:?}",
            faces.len(),
            r.verdict,
            r.receipt,
        );
    }
}
