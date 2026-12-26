//! **The four pcurve-staleness postures a mutation door holds.** Every
//! public mutation door into a [`crate::Body`] — a `pub fn` taking
//! `&mut self`, the free functions taking `&mut Body<T>`, the
//! construction tier, and `euler_kill.rs`'s ring-promotion piece doors —
//! names its posture at its own site, `// pcurve-posture: POSTURE —
//! NOTE`, held by `scripts/gates/mutation-doors.sh`: each keeps a stored
//! row current or drops it, and the finish completes the rest
//! (`docs/DESIGN.md`, `[one-way.places]`). The reason a posture is SAFE
//! lives once, here; a door's note says only what is particular to it.
//!
//! # `Maintains`
//!
//! Re-mints what it wrote before returning: the minting pass
//! itself and the fixture builders that call it, and an Euler
//! operator's site mint ([`super::site_rows`]).
//!
//! **The site mint is not the subset pass, and differs from it
//! in two places.** What it shares with the pass is that no row
//! the operator could have staled survives: on a face whose rows
//! were complete, what the operator creates on the loops it
//! rewires — new images, new joints' elements — and any image
//! or element it finds missing there is derived exactly as the
//! pass derives it, and every other row stood the surgery
//! untouched; on a face whose only gaps a null edge holds open,
//! or that the operator takes the last null edge off, so is
//! what is missing on the loops it rewires and leaves running
//! through no null edge, and a loop still held open keeps what
//! it had.
//! Where the pass would MINT — a face storing no row, or one
//! half-minted any other way — an operator's site mint leaves
//! the face as found: the finish completes it. Where the pass
//! would REFUSE — a loop that does not close, a branch that meets
//! no neighbour, a certification that refuses — the site mint
//! clears the face and the operator returns `Ok`: it runs
//! mid-surgery, on states a later door finishes describing, and
//! the finish is where a finished state is refused.
//!
//! # `Transfers`
//!
//! Disposes of every row whose KEY or MEANING the door
//! changed, rather than leaving one behind: moves it onto the
//! key that now carries what it says — the transplanted
//! half-edge's fresh key, or the two keys a parameter split
//! leaves where one edge was — and drops what no key can
//! carry, including a row whose key never moved but whose
//! chart did (the loop-re-parenting doors, the run `mef`'s
//! chord surgery or `kef`'s unsplice moves between two faces'
//! loops, and the surface setter, under which a face's whole
//! row set changes chart at once). What a door in this bucket
//! never does is return with a row that says something the
//! body no longer holds. Where a door in this bucket moves a
//! loop or run onto a face that was complete and the moved rows
//! do not stand there, it either refuses, keys-only, or — its
//! `_minting` twin — re-mints that face through the site mint
//! ([`crate::Body::plan_moved_rows`]), so a complete
//! destination on an analytic chart leaves complete, or storing
//! nothing; on a spline chart the drop stands.
//! Whether a half-edge a door mints gets a row at the mint site
//! is the minting posture ([`super::site_rows`]), and a door in
//! this bucket that mints half-edges says so in its note.
//!
//! # `Neither`
//!
//! Leaves every image as it found it — a primitive, or a write
//! the map is not keyed on — and writes on each joint it makes
//! the element it sums from the joints it bridges (a kill) or
//! carries across a null edge's point (`mev_null`), keys-only
//! and exact (`crate::pcurves`). What this bucket rests on is
//! the tier-3 pcurve pass, and only as far as that pass looks
//! (`crate::pcurves`): it reports a face missing any of its rows,
//! and a stored row that no longer certifies; it is silent about a complete
//! face whose rows were stated in another chart and certify
//! against this one, and about any face on a chart
//! [`super::chart_mints`] refuses.
//!
//! # `Completes`
//!
//! Leaves no row of the edge it describes stale: re-mints through
//! the site mint ([`super::site_rows`]) every face its
//! description moves the rows of, where that mint reaches. Those
//! faces are the ones a null edge's halves are on where the door
//! installs its first carrier, which no door before it could
//! give a row; the ones a certified edge's halves are on where
//! the door replaces its carrier, since the rows kept there
//! state the carrier and interval the edge leaves; and, for a kill that re-describes the
//! members it merges, every face a listed member's halves are
//! on, null or certified, since the kill moves a certified
//! member's end with its carrier. On such a face the site mint
//! selects ([`super::StoredRows::remints`]) it re-mints every
//! loop no other null edge holds open — every loop of it,
//! whatever it missed, once no null edge is left on it. Those
//! loops leave complete, or the face rowless where the
//! closed-form lane cannot mint it.
//!
//! **Where the site mint writes nothing, the described edge's own
//! rows go**: on a certified edge's face on a spline chart, a face
//! half-minted any other way, or a loop another null edge holds
//! open, the image of each of its halves is dropped, with the
//! elements of the joints into and out of it, and every other row
//! stands, for the finish to complete the face around them. A door
//! that reads the carrier and interval off the edge
//! (`restate_stored_edge`, `describe_at_rest`) keeps the edge's
//! rows there: what they are stated over did not move. This is the
//! one statement of that rule, which `crate::attach`'s
//! `swap_edge_curve` carries out; the doors' docs name it.

#![allow(clippy::expect_used)]

/// **No production code in any crate calls the minting pass.** The pass
/// clears what it re-derives, so a door that closed with it would
/// replace a stale row rather than refuse it; the finish completes a
/// body's rows instead. The pass is crate-private and gated to tests and
/// the `test-support` build, which the compiler holds for every crate's
/// default build; this row holds it for the code a `test-support` build
/// compiles too, over every crate's `src/` — the mutation-door walk above
/// reads `topo/src`'s `&mut Body` surface alone. A test, and an item
/// under a cfg that holds in no build without `test` or a test-only
/// feature (`test_utils::source::test_only_cfg`), are test code and
/// may call it.
#[test]
fn no_production_code_in_any_crate_calls_the_minting_pass() {
    let crates = test_utils::source::repo_root(env!("CARGO_MANIFEST_DIR")).join("crates");
    let mut sites = Vec::new();
    let mut read = 0;
    for krate in std::fs::read_dir(&crates).expect("the crates directory") {
        let krate = krate.expect("a crate entry").path();
        let src = krate.join("src");
        if !test_utils::source::holds_rust_sources(&src) {
            continue;
        }
        read += 1;
        for site in test_utils::source::production_sites(&src, &["mint_pcurves", "mint_pcurves_of"])
        {
            sites.push(format!("{}/src/{site}", krate.display()));
        }
    }
    // topo, sweep, mesh, step-import, editor-core and the rest: a walk
    // that read a handful read the wrong tree.
    assert!(read >= 10, "read {read} crate(s)");
    // The fixture builders are test-support code mounted as such; their
    // calls are test code and are not read here.
    assert!(
        sites.is_empty(),
        "production code calls the minting pass: {sites:?}. A door keeps each row it \
             touches current or drops it, and the finish completes the rest."
    );
}
