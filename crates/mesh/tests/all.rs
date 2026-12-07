//! Aggregated integration-test binary for `mesh`.
//!
//! Every `tests/*.rs` suite is included here VERBATIM via `#[path]`, so
//! this one binary stands in for one test target per suite.
//! The suite count is deliberately NOT restated in prose here:
//! `every_suite_file_is_aggregated` below checks this file against the
//! directory on every run, and a number written out beside it is a
//! second, unchecked copy of a set the compiler already knows.
//!
//! Each suite keeps its own `//!` docs and its inner attributes
//! (`#![cfg(feature = "probe")]` and friends work as module-level
//! attributes). What it does NOT keep is a `mod <helper>;` line of its
//! own: the shared helper trees are declared once, below, as modules of
//! THIS root, and a suite that wants one says `use crate::<helper>;`.
//! One declaration means one parse, one resolve, one type-check and one
//! codegen of that helper per binary instead of one per including suite.
//!
//! What that gives up: a suite file is no longer compilable as its own
//! crate root, because `crate::` now names this binary. Nothing in the
//! tree compiles them that way — `autotests = false` plus the guard below
//! make this file the only root — but it was true before and is not now.
//!
//! WHY ONE BINARY: on the CI runner (2 vCPU) the per-binary codegen+link
//! constant dominated the workspace build job — the suites are small, so
//! that constant was the bill. The figures are deliberately NOT restated
//! here: they were measured once, nothing in the repo re-takes them, and
//! the LINK/DEBUGINFO note in .github/workflows/ci.yml is the one place
//! that carries them with their date, their provenance run and the record
//! of what has since changed.
//!
//! ADDING A SUITE: drop the file in `tests/` AND add a `#[path]` line
//! below. `autotests = false` in Cargo.toml means a file that is not
//! listed here does not compile and does not run — `every_suite_file_is_
//! aggregated` below fails loudly if you forget.
//!
//! Test IDs gain a module prefix (`export::round_trip` rather than
//! `round_trip`, under binary `all` rather than binary `export`); the set
//! of tests is otherwise identical.

// The shared helper trees, declared ONCE for the whole binary. This file
// is the crate root, so a plain `mod` resolves against `tests/` —
// `tests/common/mod.rs` — and every consumer
// reaches that one instance through `use crate::<helper>;`.
//
// NO `#[path]` ON THESE, deliberately: a path attribute in this file is
// the aggregation guard's census of SUITE files
// (`every_suite_file_is_aggregated` counts them against the directory
// walk), and a helper module directory is not a suite. `mod` without the
// attribute is also what `test_utils::source::suite_files` assumes when
// it skips a directory carrying a `mod.rs`.
//
// There is no `#![allow(clippy::duplicate_mod)]` here because no file is
// loaded twice any more; if one ever is, the lint is meant to fire.
mod common;
mod euler_cube_support;

#[path = "a_cut_sphere_wedge_meshes.rs"]
mod a_cut_sphere_wedge_meshes;
#[path = "a_fraction_of_a_turn_counts_alike.rs"]
mod a_fraction_of_a_turn_counts_alike;
#[path = "a_remnant_keeps_its_seam.rs"]
mod a_remnant_keeps_its_seam;
#[path = "budget_meter.rs"]
mod budget_meter;
#[path = "cert10r1_assembly_accounting.rs"]
mod cert10r1_assembly_accounting;
#[path = "d9_mesh_goldens.rs"]
mod d9_mesh_goldens;
#[path = "errors.rs"]
mod errors;
#[path = "exact_vs_mesh.rs"]
mod exact_vs_mesh;
#[path = "faces_that_bound_no_region.rs"]
mod faces_that_bound_no_region;
#[path = "fitted_refusals.rs"]
mod fitted_refusals;
#[path = "genus.rs"]
mod genus;
#[path = "iso_rectangle_door.rs"]
mod iso_rectangle_door;
#[path = "issue111_az_needle.rs"]
mod issue111_az_needle;
#[path = "issue1362_band_placement.rs"]
mod issue1362_band_placement;
#[path = "issue303_signed_volume_recentring.rs"]
mod issue303_signed_volume_recentring;
#[path = "issue555_subfloor_cap.rs"]
mod issue555_subfloor_cap;
#[path = "issue685_nu1_sizing.rs"]
mod issue685_nu1_sizing;
#[path = "issue896_pole_guard.rs"]
mod issue896_pole_guard;
#[path = "issue897_s65_cost.rs"]
mod issue897_s65_cost;
#[path = "k_funnel_composition.rs"]
mod k_funnel_composition;
#[path = "lift_probes.rs"]
mod lift_probes;
#[path = "lofted_circle.rs"]
mod lofted_circle;
#[path = "loops_the_meridian_guard_admits.rs"]
mod loops_the_meridian_guard_admits;
#[path = "loops_with_no_rim.rs"]
mod loops_with_no_rim;
#[path = "m5_pr11_trimmed.rs"]
mod m5_pr11_trimmed;
#[path = "m5_s10_face_sense.rs"]
mod m5_s10_face_sense;
#[path = "m5_s11_concave_sense.rs"]
mod m5_s11_concave_sense;
#[path = "m7_nurbs_trimmed.rs"]
mod m7_nurbs_trimmed;
#[path = "meridian_free_face.rs"]
mod meridian_free_face;
#[path = "mesh10r1_digest.rs"]
mod mesh10r1_digest;
#[path = "mesh10r1_probes.rs"]
mod mesh10r1_probes;
#[path = "mesh10r2_digest.rs"]
mod mesh10r2_digest;
#[path = "mesh10r2_probes.rs"]
mod mesh10r2_probes;
#[path = "mesh11_arc_branch.rs"]
mod mesh11_arc_branch;
#[path = "mesh11r1_probes.rs"]
mod mesh11r1_probes;
#[path = "mesh11r2_probes.rs"]
mod mesh11r2_probes;
#[path = "mesh12_rim_row_reach.rs"]
mod mesh12_rim_row_reach;
#[path = "mesh7r1_probes.rs"]
mod mesh7r1_probes;
#[path = "mesh8r1_probes.rs"]
mod mesh8r1_probes;
#[path = "mesh8r2_probes.rs"]
mod mesh8r2_probes;
#[path = "newell_probes.rs"]
mod newell_probes;
#[path = "patch_memo.rs"]
mod patch_memo;
#[path = "perf1_torus_sizing.rs"]
mod perf1_torus_sizing;
#[path = "placed_balls.rs"]
mod placed_balls;
#[path = "prisms.rs"]
mod prisms;
#[path = "probe_review.rs"]
mod probe_review;
#[path = "profile_overrides.rs"]
mod profile_overrides;
#[path = "quadric_pair_sections.rs"]
mod quadric_pair_sections;
#[path = "r1_probe_bool_route.rs"]
mod r1_probe_bool_route;
#[path = "r1_probe_hash.rs"]
mod r1_probe_hash;
#[path = "r1_probes_issue303.rs"]
mod r1_probes_issue303;
#[path = "r2_bool_door.rs"]
mod r2_bool_door;
#[path = "r2_bytes.rs"]
mod r2_bytes;
#[path = "r2_cert9_probes.rs"]
mod r2_cert9_probes;
#[path = "r2_mesh2_probes.rs"]
mod r2_mesh2_probes;
#[path = "r2_mesh6_probes.rs"]
mod r2_mesh6_probes;
#[path = "r2_split_door.rs"]
mod r2_split_door;
#[path = "reach_probes.rs"]
mod reach_probes;
#[path = "review_m2_pr6_cert_oracle.rs"]
mod review_m2_pr6_cert_oracle;
#[path = "review_m2_pr6_checkmesh_audit.rs"]
mod review_m2_pr6_checkmesh_audit;
#[path = "review_m2_pr6_determinism.rs"]
mod review_m2_pr6_determinism;
#[path = "review_m2_pr6_errors.rs"]
mod review_m2_pr6_errors;
#[path = "review_m2_pr6_walk_shapes.rs"]
mod review_m2_pr6_walk_shapes;
#[path = "review_m3_pr1_mesh.rs"]
mod review_m3_pr1_mesh;
#[path = "revolves.rs"]
mod revolves;
#[path = "rowless_cylinders.rs"]
mod rowless_cylinders;
#[path = "sizing_theorem_rows.rs"]
mod sizing_theorem_rows;
#[path = "spline_section_trims.rs"]
mod spline_section_trims;
#[path = "split_rulings.rs"]
mod split_rulings;
#[path = "the_one_face_ball.rs"]
mod the_one_face_ball;
#[path = "wedge.rs"]
mod wedge;
#[path = "winding_rows.rs"]
mod winding_rows;

test_utils::every_suite_file_is_aggregated!();

/// **The ε inventory — `sizing::SizingTols`'s ledger written as a gate rather
/// than as a sentence.**
///
/// Every `eps` identifier in the PRODUCTION half of `crates/mesh/src`
/// (comments and literal bodies removed by
/// [`test_utils::source::code_only`]) is counted per file and pinned
/// below, so a new ε read cannot land without either appearing in this
/// table or turning it red.
///
/// **Why a gate and not a list.** `sizing::SizingTols` used to carry a list —
/// *"ε reaches three places from here and no more"* — and it was short
/// by one for two milestones: `walk::iso_side_starts` reads ε to decide
/// whether a traversal opens an iso side or repeats its predecessor's
/// coordinate bitwise. A wrong list is invisible. This row is what
/// makes the ledger falsifiable; the *meaning* of each read stays at
/// its own site, because a count cannot carry it.
///
/// # What the tokens are, per file
///
/// Roles, not line numbers: lines move, so every citation in this
/// crate's ε inventory names a target instead. A **carrier** passes
/// the band on (a parameter, a field, a hand-off); a **terminal read**
/// is one of `Eps`'s four operations, and the operation column is
/// the inventory.
///
/// - **`tessellate.rs` — 2 carriers, no reads.** ε ENTERS the crate
///   here and nowhere else: `Eps::at(tol)` bound to a local, and the
///   `SizingTols` field initialiser. 1 + 1 = 2.
/// - **`sizing.rs` — 2 carriers, no reads.** The `SizingTols::eps`
///   field declaration and the `tol.eps()` inside `Eps::at` — the
///   crate's ONE raw read of `Tol::eps()`, which is the seam and is
///   pinned here so a second one moves this number. The four
///   operations are DEFINED in this file and called in none of it, so
///   its read column is empty; a definition is not a read. 1 + 1 = 2.
/// - **`memo.rs` — 4 carriers, no reads.** The patch memo's key
///   FOLDS ε: `FaceInputs::eps` (the field declaration), its
///   initialiser `eps: ambient.eps` (two tokens — the field, and a
///   raw f64 taken from the ambient `Tolerance`, NOT from `Eps`: it
///   is bytes for a digest, never a band), and the key writer's
///   `w.f64(self.eps)`. Nothing here decides against ε; the fold is
///   what makes an ε change miss every face, so the memo can never
///   serve a patch meshed under another band. 1 + 2 + 1 = 4, and no
///   operation.
/// - **`curved.rs` — 6 carriers, no reads.** Two hand-offs out of
///   `SizingTols` (`walk::loop_polygon`, `require_swept_rectangle`),
///   two `eps` parameters, one hand-off to `entries_off_bbox`, and
///   `entries_off_bbox`'s own single `gap_is_noise` call — the banded
///   swept-rectangle domain guard, which REFUSES a face and moves no
///   coordinate. 2 + 2 + 1 + 1 = 6. The guard's terminal read is
///   `gap_is_noise`'s, counted in `walk.rs`: this file hands the band
///   to a predicate rather than comparing against it, which is why it
///   carries six carriers and no operation.
/// - **`trimmed.rs` — 3 carriers, 1 `pad`.** Two hand-offs to
///   `cert::verdict` (the emit pass's and `walk_face`'s), and
///   `d / tol.eps.pad(bound)` in the deviation probe. **Not a bar**: ε is a continuous addend
///   in a denominator, so it scales `worst_ratio` — a `pub`
///   measurement field — at every call, monotonically. The block is
///   absent from a default build (`budget` feature). The one token and
///   the one call are the same expression.
/// - **`walk.rs` — 9 carriers, 5 reads (1 `separates`, 3
///   `coincident`, 1 `dominates`).** **Three** `eps` parameters
///   (`gap_is_noise`, `iso_side_starts`, `loop_polygon`), **one**
///   hand-off (`loop_polygon`'s call to `iso_side_starts`), and
///   **five** terminal reads: `gap_is_noise`'s
///   `dominates(gap * lever)` (one predicate, and since issue 868 one
///   call site — `curved`'s domain guard, which refuses a face),
///   `iso_side_starts`' `separates(radial)`, `pole_index`'s
///   `coincident(norm)` (the pole-membership find — the ONE home both
///   `pole_v` and the issue-896 guard consume), `loop_polygon`'s
///   `coincident_declared` closure, whose `coincident(d)` asks
///   whether two DECLARED vertices of one loop are the same point,
///   and the issue-896 guard's own `coincident(gap)`, asking whether
///   a junction × pole pair the classification passes over coincides.
///   3 + 1 + 5 = 9 carriers; 1 + 3 + 1 + 0 = 5 reads.
///
/// **Six terminal reads across the crate** — `walk.rs`'s five plus
/// `trimmed.rs`'s `pad`, which is the whole of the read column and
/// sums to the same six the operation totals do (1 `separates` +
/// 3 `coincident` + 1 `dominates` + 1 `pad`).
///
/// # Why the operation column is the pin that matters
///
/// The carrier column is a token walk and always was. The operation
/// column is not: `Eps` holds its band in a private field with no
/// accessor, so **a `mesh` read of ε is one of these four calls or it
/// does not compile**. What that leaves for a textual row is the one
/// thing the type cannot forbid — a raw f64 re-extracted through a new
/// accessor on `Eps` itself, or a second `Tol::eps()`. The second is
/// the easy half: it spells `eps`, so it moves the carrier count of
/// whichever file writes it, and `sizing.rs` is pinned at 2 because
/// the seam lives there. The first is hole 1 below, which states
/// which column catches it, having planted it.
/// A read that ports to no operation
/// would have to be recorded at its site with the reason; there is no
/// such read in the crate today, and the read column being exactly
/// the crate's terminal-read count is the statement of that.
///
/// **The per-file totals above are pinned; every other number in this
/// doc is hand-written and is not.** They are checkable — each file's
/// breakdown sums to its pinned totals, which is the arithmetic a
/// reader can run and the reason it is written that way. An earlier
/// draft of `walk.rs`'s line said *"three parameters, four hand-offs
/// and three terminal reads"* and summed to 10 against a pinned 12: a
/// hand-written narrative that did not add up, in the doc of the pin
/// that replaced a hand-written list for going stale.
///
/// **That has happened twice.** #887 moved `curved.rs` from 7 to
/// 6, re-pinned the total, and left this doc's breakdown of it summing
/// to the old number — the pin stayed GREEN while its own account of
/// what it counted went false, which is the failure mode the pin
/// exists to make impossible one level down. The arithmetic above is
/// the only thing standing between a reader and that, and it is
/// hand-run. **Whoever next changes an ε read re-runs every sum on
/// this list, not just the file they touched.**
///
/// # What this cannot match, and it is a work order
///
/// 1. **A read that does not spell `eps` — retired as a hole, and it
///    was closed by a MECHANISM rather than by this row.** ε bound to
///    another name is now an `Eps`, and an `Eps` has no accessor, so
///    a read of it is one of the four operations the second column
///    counts. The way back out is a raw accessor written on `Eps`
///    itself, and both of its halves are pinned: the accessor UNUSED
///    is dead code and reds the lint gate, and USED it must name the
///    band at its call site, which moves that file's carrier count —
///    while a raw comparison put where an operation stood moves the
///    read count down. Measured, not asserted: planting
///    `if d <= eps.raw()` over `loop_polygon`'s `coincident` call reds
///    this row on `walk.rs`'s read column (`[1, 3, 1, 0]` →
///    `[1, 2, 1, 0]`). What that plant also showed is that the CARRIER
///    column does not see the accessor's own body — `fn raw(self) ->
///    f64` in `sizing.rs` spells no `eps` — which is why the READ
///    column, not the carrier column, is this row's load-bearing half.
///    **The residue is UFCS**: `Eps::coincident(band, x)`, with the
///    band held under a name that is not `eps`, is a real read that
///    neither column sees — the read column matches `.coincident(`
///    with a leading dot, and the carrier column matches the
///    identifier `eps`. Nothing in the crate is written that way and
///    nothing checks that it stays so; it is recorded here because a
///    bypass hunt should start from the known gap rather than from
///    scratch. Widening the read column to the bare method name would
///    fire on this row's own prose, which is the trade not taken.
/// 2. **Which KIND of read it is — no longer the reader's alone.** The
///    operation column says whether a read separates, identifies,
///    dominates or pads, because the caller had to pick one to
///    compile. What it still cannot say is whether the KIND CHOSEN is
///    the right one: `coincident` where `dominates` was meant differs
///    only at the band edge, and no count can see that. That judgement
///    is the reader's, at the site, and `Eps`'s own rows pin the
///    edges it turns on.
/// 3. **The test half of each file** — deliberately, because a test
///    that reads ε is not a place ε reaches the mesh. **The cut is
///    crude and its failure modes are not symmetric.** It is the first
///    line equal to `#[cfg(test)]` at column 0 that OPENS a test half;
///    one that mounts another file (`#[cfg(test)] mod <name>;`, with or
///    without a `#[path]` between) is not a cut, because the text it
///    declares is not this file's and everything below it is still
///    production — `lib.rs` carries two such mounts and no cut. The row
///    asserts there is at most one real cut, so the cut is unambiguous. A file with no such
///    line counts WHOLE — conservative, so it over-counts rather than
///    under-counts. `tessellate.rs` is the crate's only such file now;
///    `trimmed.rs` was one until #887 gave it a test module, which is
///    why this sentence states the RULE and treats the roster as
///    perishable. An
///    INDENTED `#[cfg(test)]` does not cut at all (`nurbs_cert.rs` has
///    two, gating items inside a module) — also conservative. The one
///    unsound direction is **production code placed after a trailing
///    test module**, which this cut would not see; nothing in the crate
///    is written that way and nothing checks that it stays so.
/// 4. **Compensating changes inside one file.** A read deleted and
///    another added in the same file leaves the total unmoved. A read
///    MOVED between files IS caught — both counts change.
/// 5. **An identifier a macro assembles** (`concat_idents!`, `paste!`),
///    or one inside an `include!`d file. [`test_utils::source::code_only`]
///    is a lexer, not an expander, so this one is a property of the
///    METHOD and not of this tree: there is nothing to re-check per
///    crate, and no mechanism could close it short of expansion.
///    **The raw-string hole that used to stand here is gone**, and it
///    was closed by a mechanism rather than by a claim: the shared
///    lexer now models all five string prefixes, pinned by
///    `test_utils::source`'s own
///    `a_raw_string_closes_at_its_own_delimiter_and_loses_no_following_code`,
///    which is the register that re-takes it. This row therefore no
///    longer asserts anything about raw strings in `crates/mesh/src` —
///    it does not need to.
///
/// # The walk is shared, and that was not free
///
/// The traversal is [`test_utils::source::rust_sources`], **recursive**.
/// An earlier version of this row hand-rolled a flat `read_dir`, which
/// left `crates/mesh/src/<any-subdir>/*.rs` invisible — the pin stayed
/// green over two planted reads. Sharing the *predicate* and re-forking
/// the *walk* is half a fix: `topo`'s equivalent traversal
/// (`source_walk::crate_sources`) is `pub(crate)`, the identical
/// obstacle `code_only` was moved to remove, and re-forking it
/// reproduced exactly the defect the sharing was for.
/// Whether the top-level `#[cfg(test)]` at `i` MOUNTS another file
/// (`mod <name>;`, optionally through intervening attributes) rather
/// than opening this file's test half.
///
/// A mount declares a SEPARATE source file. Its text is not this file's,
/// so nothing after the mount is test code and the walk reaches the
/// mounted file on its own (or, for a `#[path]` mount, that file lives
/// under another root and is out of this inventory's scope either way).
/// Treating a mount as a cut would hide every production line below it
/// from the ε columns — the one unsound direction this row has.
fn mounts_a_module(lines: &[&str], i: usize) -> bool {
    lines[i + 1..]
        .iter()
        .find(|l| !l.trim_start().starts_with('#') && !l.trim().is_empty())
        .is_some_and(|l| {
            let l = l.trim_start();
            (l.starts_with("mod ") || l.starts_with("pub mod ")) && l.trim_end().ends_with(';')
        })
}

#[test]
#[allow(clippy::expect_used)]
fn the_eps_inventory_is_pinned() {
    // The four operations, in the order the read column reports them.
    const OPS: [&str; 4] = ["separates", "coincident", "dominates", "pad"];
    // (file, ε CARRIER tokens, one READ count per op above).
    // `cert.rs`'s one read is the certificate verdict's
    // (`cert::verdict`): whether the rounding allowance is small beside
    // ε, so that it may be applied. `cert.rs` carries the band two steps
    // more (`cert::FaceVerdict::read`, the one reading of a face's
    // triangles, takes it and hands it to that verdict); `curved.rs`
    // carries it one step to hand it to `read`, and `trimmed.rs` two (its
    // emit pass's and its walk's, `walk_face`). `join.rs` carries it to
    // `read` for the pieces of a side split where the patches join
    // (`join::split`), which `tessellate.rs` hands it.
    const PINNED: [(&str, usize, [usize; 4]); 8] = [
        ("cert.rs", 4, [0, 0, 1, 0]),
        ("curved.rs", 7, [0, 0, 0, 0]),
        ("join.rs", 2, [0, 0, 0, 0]),
        ("memo.rs", 4, [0, 0, 0, 0]),
        ("sizing.rs", 2, [0, 0, 0, 0]),
        ("tessellate.rs", 3, [0, 0, 0, 0]),
        ("trimmed.rs", 3, [0, 0, 0, 1]),
        ("walk.rs", 9, [1, 3, 1, 0]),
    ];
    let src = test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR")).join("src");
    let needle = concat!("e", "ps");
    let mut found: Vec<(String, usize, [usize; 4])> = Vec::new();
    for path in test_utils::source::rust_sources(&src) {
        let name = path
            .strip_prefix(&src)
            .expect("a walked file lies under mesh/src")
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(&path).expect("a readable source file");
        let code = test_utils::source::code_only(&text);
        let lines: Vec<&str> = code.lines().collect();
        let cuts: Vec<usize> = (0..lines.len())
            .filter(|i| lines[*i] == "#[cfg(test)]" && !mounts_a_module(&lines, *i))
            .collect();
        assert!(
            cuts.len() <= 1,
            "{name} has {} top-level `#[cfg(test)]` lines that begin a test half, so the \
             production/test cut is ambiguous. See this row's docs on what the cut assumes.",
            cuts.len()
        );
        let prod: String = lines[..cuts.first().copied().unwrap_or(lines.len())].join("\n");
        // Identifier occurrences, not substrings: `steps` and
        // `grid_steps` are not ε carriers and outnumber the real ones.
        let carriers = prod
            .match_indices(needle)
            .filter(|(i, _)| {
                let before = prod[..*i].chars().next_back();
                let after = prod[i + needle.len()..].chars().next();
                let ident = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
                !ident(before) && !ident(after)
            })
            .count();
        // CALLS, not definitions: the leading `.` is what separates
        // `eps.coincident(d)` from `fn coincident(` in `sizing.rs`,
        // and it is why the file that DEFINES the four operations
        // reports none of them. Prose cannot reach this either — the
        // walk is over `code_only`, and `dominates` is a word this
        // crate's comments use.
        let reads = OPS.map(|op| prod.matches(&format!(".{op}(")).count());
        if carriers > 0
            || reads.iter().any(|n| *n > 0)
            || PINNED.iter().any(|(pinned, _, _)| *pinned == name)
        {
            found.push((name, carriers, reads));
        }
    }
    found.sort();
    let pinned: Vec<(String, usize, [usize; 4])> = PINNED
        .iter()
        .map(|(path, carriers, reads)| ((*path).to_string(), *carriers, *reads))
        .collect();
    assert_eq!(
        found, pinned,
        "the ε inventory moved. That is not a failure to silence. A moved CARRIER \
         count means the band reaches a new place, or a raw f64 was extracted from \
         `Eps` — `sizing::SizingTols`'s ledger and this row's per-file breakdown both \
         owe an update. A moved READ count means a terminal read was added, removed \
         or re-kinded: the operation the caller picked IS its classification, so \
         check the band edge is the one that read wants (`Eps`'s own rows pin the \
         edges), then re-pin."
    );
    // The crate's terminal reads and its named operations are the same
    // seven things, which is the whole claim: `Eps`'s methods ARE the
    // inventory. Stated as a total so the per-file rows above cannot
    // drift from the sentence in this row's docs.
    let total: usize = found.iter().flat_map(|(_, _, r)| r.iter()).sum();
    assert_eq!(
        total, 7,
        "the crate has seven terminal ε reads; the operation columns must sum to them"
    );
}
#[path = "r2_mesh7_probes.rs"]
mod r2_mesh7_probes;
#[path = "r2_sense_e2e.rs"]
mod r2_sense_e2e;

#[path = "a_pending_face_is_refused_before_meshing.rs"]
mod a_pending_face_is_refused_before_meshing;
#[path = "route_rows.rs"]
mod route_rows;
#[path = "the_one_slit_band.rs"]
mod the_one_slit_band;
