//! **A fit's readers read wrong, one site at a time**: a test build takes
//! the old reading at the site `PCERT_RADIAL_PAIR_MUTANT` names at compile
//! time ([`SITES`]), each a reader that charges a fit (`Pcurve::Fitted`)
//! what its check bounded. Each production site keeps a one-line hook
//! that asks its own function here, which answers nothing unless its site
//! is named. `option_env!` because `scripts/gates/no-ambient-env.sh`
//! forbids a runtime read in `crates/*/src`.

/// Every site this module's hooks name.
pub(crate) const SITES: [&str; 4] = [
    "arrived-fit-dropped",
    "seam-face-arm-dropped",
    "quad-fit-envelope-dropped",
    "clearance-beside-unmoved",
];

fn on(site: &str) -> bool {
    debug_assert!(SITES.contains(&site), "an unlisted mutant site: {site}");
    option_env!("PCERT_RADIAL_PAIR_MUTANT") == Some(site)
}

/// A joint's predecessor read as no fit's where a fit placed it
/// (`pcurves::decision::Arrived::of`; its row is `pcurves::fitted_arm_rows`'
/// `a_fit_arriving_at_a_joint_is_charged_its_allowance`; review R1).
pub(crate) fn arrived_fit_dropped() -> bool {
    on("arrived-fit-dropped")
}

/// The seam's spline side read with no allowance where a fit placed its
/// point (`pcurves::mint::seam_face`; its row is `pcurves::fitted_arm_rows`'
/// `a_seam_side_a_fit_places_carries_its_allowance`; review R1).
pub(crate) fn seam_face_arm_dropped() -> bool {
    on("seam-face-arm-dropped")
}

/// The quadrature's trimmed lane charges a fit's chord no envelope
/// (`props::quad_lane::chord_envelope`; its row is `quad_lane`'s
/// `a_fits_chord_is_charged_its_envelope`; review R1 and R2's mutant (b)).
pub(crate) fn quad_fit_envelope_dropped() -> bool {
    on("quad-fit-envelope-dropped")
}

/// Clearance reads a fit beside its deck element on the sheet it is
/// stored on, its translation dropped (`clearance::row_of`,
/// `clearance::row_at_interval`; their rows are `clearance`'s
/// `a_fit_read_beside_is_boxed_and_read_where_its_sheet_is`).
pub(crate) fn clearance_beside_unmoved() -> bool {
    on("clearance-beside-unmoved")
}
