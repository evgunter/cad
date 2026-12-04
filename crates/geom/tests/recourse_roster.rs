//! **The roster: every predicate name this crate decides is read, and
//! every site the reader cannot read is listed with what carries its
//! name.**
//!
//! The reader is `test_utils::source::predicate_census`, the tree's one
//! home for this walk, and the checks every roster makes of it are
//! `test_utils::source::roster_violations` — the harness every crate's
//! roster runs, and the one the tree-wide coverage row
//! (`test-utils/tests/predicate_name_coverage.rs`) asks a deciding crate
//! for. It reads a name at a `decide*` call, or out of a carrier
//! declared in [`CARRIERS`]. **What it cannot read it reports**, and
//! each is a red row here: a site whose name is a `const` this file does
//! not declare, an indirect site not in [`INDIRECT`] (keyed by the `fn`
//! it stands in, `<file>: <fn>: <head>`, so each forwarder is an entry
//! by name and a new one reds until it is declared), a spelling it does
//! not know, and a file it does not walk.
//!
//! A funnel that hands on the name its caller gives it is spelled so no
//! other call shares its token — `*_as`, "decided as" the row it is
//! handed — and declared in [`CARRIERS`], so its callers' names are read.
//! No door table: geom's names reach their callers' doors through the
//! callers' own crates.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use test_utils::source::{FORWARDS, NameCarrier, crate_dir, predicate_census, roster_violations};

/// The funnels whose literal arguments are names.
const CARRIERS: &[NameCarrier] = &[
    // The forwarders a `FORWARDS` line names, declared so their callers'
    // names are read (`roster_violations` holds each line to one).
    NameCarrier::Call("read_in_as"),
    NameCarrier::Call("ring_half_as"),
    // A spiric regime's rows, named at its readers' `sites`.
    NameCarrier::Call("rows_as"),
    NameCarrier::Call("stable_azimuth_as"),
    NameCarrier::Call("off_as"),
    // The ring half's row, `geom::RING_ROW`, named where the ring is
    // decided.
    NameCarrier::Const("RING_ROW"),
    // The blend's spine-regularity token, decided under its caller's row.
    NameCarrier::Call("regular_as"),
    NameCarrier::Call("read_as"),
    // `geom_core::k_stats::straddle`, the straddle door: it records under
    // the name it is handed as `decide*` does, so its literal is a name,
    // declared here as every roster whose crate calls it declares it.
    NameCarrier::Call("straddle"),
    // A spindle sheet's ends, each named at `SpindleEnd::row`.
    NameCarrier::Table("SpindleEnd"),
];

const ROW_FIELD: &str = "a field of a row struct, whose names are read at the struct's literal";
const CALLERS_CRATE: &str = "a public door whose caller names the row (`Ray::ahead`), read in the \
                             calling crate's own census";

const CARRIER_CALL: &str = "a declared carrier's call holding no literal name: the name comes from \
                            its enclosing function's caller or a binding, named here by the call's \
                            first argument";

const CLOSED_TYPE: &str = "a closed type's `row()`, whose names the census reads where the type \
                           spells them: a declared `NameCarrier::Table`";

const CLOSURE_FORWARDS: &str = "a closure bound in this `fn` hands on its callers' names, read where \
                                its callers call it (a declared carrier, or a `decide*` spelling); \
                                keyed by its `fn` until the census keys a closure by its binding \
                                (`work/onecopy/the-census-keys-no-closure-forwarder-by-its-binding.md`)";

/// The indirect sites, as `<file>: <expr>`, with what carries the name.
const INDIRECT: &[(&str, &str)] = &[
    ("azimuth.rs: principal_as: Window::Angle", CARRIER_CALL),
    ("azimuth.rs: read_in_as: row", FORWARDS),
    ("azimuth.rs: stable_azimuth_as: row", FORWARDS),
    ("chart_point.rs: point: name", CLOSURE_FORWARDS),
    ("curves.rs: ahead: site", CALLERS_CRATE),
    ("curves.rs: spiric_regime: sites.off_axis()", ROW_FIELD),
    ("curves.rs: spiric_regime: sites.two_ovals()", ROW_FIELD),
    ("surfaces/radius.rs: decided_positive: site", ROW_FIELD),
    ("surfaces/ring.rs: half: site", ROW_FIELD),
    ("surfaces/sheet.rs: decided: end.row()", CLOSED_TYPE),
    ("surfaces.rs: regular_as: site", FORWARDS),
    ("surfaces.rs: ring_half_as: name", FORWARDS),
];

/// **The census meets the harness every roster shares**, and reads
/// names, so the row does not pass over an empty walk.
#[test]
fn every_decided_name_is_read_and_every_site_is_listed() {
    let src = crate_dir(env!("CARGO_MANIFEST_DIR")).join("src");
    let census = predicate_census(&src, CARRIERS);
    assert!(
        !census.names.is_empty(),
        "the census read no name in {}",
        src.display()
    );
    let violations = roster_violations(&src, &census, CARRIERS, Some(INDIRECT));
    assert!(violations.is_empty(), "{}", violations.join("\n"));
}
