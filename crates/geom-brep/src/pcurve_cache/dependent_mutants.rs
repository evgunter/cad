//! **The mutants a dependent crate's rows read**: the hooks of
//! `pcurve_cache::mutants` whose rows live in topo, which compiles this crate
//! without `cfg(test)`, so they are on under `test-support` as well
//! (topo's tests turn it on). Each answers nothing unless
//! `PCERT_RADIAL_PAIR_MUTANT` names its site at compile time.

/// Every site this module's hooks name.
pub(crate) const SITES: [&str; 3] = [
    "split-child-unchecked",
    "described-fit-admitted",
    "earned-refuses-a-fit",
];

fn on(site: &str) -> bool {
    debug_assert!(SITES.contains(&site), "an unlisted mutant site: {site}");
    option_env!("PCERT_RADIAL_PAIR_MUTANT") == Some(site)
}

/// A split child's held fit is checked, and its row stored, over the
/// fit's whole knot domain instead of the child's own sub-span
/// (`PcurveCache::certify_stated_image`; its rows are geom-brep's
/// `fitted_arm_rows::a_split_child_of_a_fit_is_its_own_spans` and topo's
/// `a_split_of_a_fit_in_a_body_holds_each_childs_own_span`).
pub(crate) fn split_child_unchecked() -> bool {
    on("split-child-unchecked")
}

/// A description stating a fit taken through the description door as a
/// stated image, where the door refuses it (`certify::canonical_of`; its
/// row is topo `pcurves::fitted_arm_rows`'
/// `a_described_fit_is_refused_at_the_description_door`; review R1).
pub(crate) fn described_fit_admitted() -> bool {
    on("described-fit-admitted")
}

/// A row crossed as no image (a fit) refused at the target where its lane
/// would fit its own (`RowImage::earned`; its row is topo
/// `pcurves::fitted_arm_rows`' `a_fit_crossed_is_fitted_again_at_the_target`;
/// review R1).
pub(crate) fn earned_refuses_a_fit() -> bool {
    on("earned-refuses-a-fit")
}
