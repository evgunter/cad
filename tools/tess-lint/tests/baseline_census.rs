//! **The baseline censuses: their one home.**
//!
//! Two censuses over one committed artefact,
//! `docs/tess-budget-data/tess-budget-baseline.csv`: the FACE-IDENTITY
//! census — how many rows a rule-4 swap could wave through, and how
//! much of the corpus is a scene where a re-key costs no comparison —
//! and the SIZING census, what the tour's mesh and its sizing come to
//! folded through the gate's own accumulator. Both are readings of a
//! committed file that a re-baseline moves, and a number transcribed
//! into prose is a number nothing can check, so both are counted here
//! rather than written down. **A census has one executable home and
//! every other site points at it**, because a pointer cannot go
//! stale — the cure this tree's own CI comment states for the rule
//! roster next door.
//!
//! **That rule is the standard here, and the tree meets it for these
//! two censuses.** `lib.rs`'s module docs point here for the
//! face-identity count and for the split bound's equality reading,
//! both of which they used to transcribe. `docs/TESS-BUDGET.md`
//! carries no CURRENT figure from either census: what it says about
//! the committed file today is one command and one test, and the
//! absolutes still in it are labelled at their own sites as readings
//! of the pre-fix tree or of one named past cut — dated records,
//! which the doctrine above exempts because the date is what makes
//! them records.
//!
//! **Neither census can edit that document, and that is the residue
//! this leaves.** A re-cut reds the assertions below and leaves the
//! labelled comparisons standing; they stay TRUE, because each names
//! the cut it reads, but nothing re-takes them and nothing needs to.
//! What a re-cut must not produce is a new unlabelled absolute — and
//! no test can see one arrive.
//!
//! **Where a site cites a test by NAME, the name is guarded rather
//! than trusted — and the guard is not uniform, which is said rather
//! than implied.** `the_sites_that_cite_this_census_cite_names_it_has`
//! below names each cited test as a path expression, so a RENAME is a
//! compile error in this file wherever the citation lives; that arm
//! covers every site. The second arm asserts that the citing text
//! still spells the name, and it reaches `docs/TESS-BUDGET.md` alone.
//!
//! **What the second arm does not reach, named because an unguarded
//! citation nobody has listed is a different thing from one nobody
//! knew about.** Two `tools/tess-lint` sites —
//! `src/lib.rs`'s doc on the split bound and
//! `tests/report_columns_pin.rs`'s module docs — cite a test here by
//! name, and reading either would make this file a site that reads
//! Rust source as text, which `crates/test-utils`' reader census
//! ledgers and which this dependency-free cargo root could only do
//! with a hand-rolled reader. Both carry the FILE path beside the
//! name, and a dead path greps distinctively. Tracker rows under
//! `work/instr/` and `work/meta/` cite them too, and those are
//! excluded on a different ground: a tracker row is a dated record
//! that gets DELETED with its program, so wiring one in would red
//! this file on an ordinary tracker edit and again the day the
//! program closes. Neither exclusion is an accident and neither is
//! free — a citation at any of those sites can drift off a name with
//! nothing reddening, and only the rename arm reaches them.
//!
//! A path citation greps distinctively when it dies; a test name
//! resolves forever while rotting, so it gets what guard there is.
//!
//! **No figure is asserted twice, and the split is which function
//! asserts what.** The corpus counts — rows, sized rows, the scenes
//! holding them — are the face-identity census's; the sizing sums
//! start where those leave off and restate none of them, and the two
//! percentages the report prints are quotients of the one pair against
//! the other.
//!
//! # The sweep's definition, beside its result
//!
//! Over `docs/tess-budget-data/tess-budget-baseline.csv`, read through
//! [`parse`] — so these censuses count exactly what the gate parses,
//! not what a separate reader thinks the columns mean:
//!
//! * a **row** is one parsed [`Row`]: one face of one scene;
//! * a row is **sized** when it carries the Hessian-sized block
//!   (`Row::nurbs` is `Some`) — every column from `u0` on is filled;
//! * a row's **identity** is [`identity_readings`], which is
//!   [`IDENTITY_COLUMNS`] as rule 4 compares it. It is the crate's own
//!   definition and not a copy of it: an eighth entry in that list
//!   lengthens the key here, so the census cannot go on grouping on
//!   seven columns while the gate parses eight;
//! * a **pair** is two rows OF ONE SCENE with equal identities. They
//!   necessarily have different ordinals (`parse` refuses a repeated
//!   `(scene, face)`), so each pair is a swap rule 4 would wave
//!   through. Counted unordered: a group of `k` equal rows is
//!   `k·(k−1)/2` pairs.
//!
//! The face-identity census is taken over the SIZED rows, because an
//! unsized swap costs rule 2 nothing — that restriction is the
//! load-bearing one, and the corpus-wide figure below is here to show
//! how much work it does rather than because anything gates on it.
//!
//! The sizing census folds the parsed rows through [`SceneTotals`],
//! the same accumulator the CLI's report header and the gate's
//! per-scene table use, so it counts what the gate counts. Its cell
//! sums are over the sized rows alone, because [`SceneTotals::add`]
//! adds a cell count only where there is one.
//!
//! # The face-identity census
//!
//! `lib.rs`'s module docs say what rule 4's precondition cannot see —
//! two faces of one scene agreeing on every [`IDENTITY_COLUMNS`] entry
//! and swapping ordinals — and deliberately do not say how many there
//! are. This census says how many, by counting them.
//!
//! ## The transcription sweep, and its hit list
//!
//! The sweep looks for prose copies of the figures the two censuses
//! assert. **Its pattern is re-derived from the assertions below each
//! time and is not written here**, because it goes stale at the next
//! re-cut. No rule says when to run it. The latest run was on
//! 2026-12-26, over the tree's
//! `md`, `rs`, `py`, `sh`, `toml` and `yml` files, and found no
//! current-tense copy outside this file;
//! `work/instr/baseline-census-transcription-sweep-literals-stale.md`
//! records its pattern.
//!
//! **What it cannot match**: a copy that paraphrases the figures without
//! repeating a literal, a copy in a non-text artefact, and a figure too
//! short to search for alone (the sized-row and scene counts). A short
//! phrase also matches text about other subjects, which is read out
//! rather than counted.
//!
//! The first run used the literals of its day, `8 pairs` / `16 of` /
//! `22,545` / `1327` / `five of the eight`, none of which the census
//! asserts any more. Four hits on the face-identity figures:
//!
//! * `lib.rs`'s module docs — FIXED, they now point here.
//! * `work/instr/C15.md` — FIXED, points here.
//! * `D201` — FIXED, pointed here; it closed with METER and is
//!   recoverable at `2723839067e8` (`docs/DOC-LEDGER.md`, sweep 10).
//! * `work/code-quality/logs/SMELL-KPW-LOG.md` — **NOT FIXED, and
//!   deliberately.** It is a dated unit record in `logs/`, and a log
//!   entry is what the unit reported on the day it reported it. Its
//!   figures were correct against the tree it closed on; editing them
//!   now would make the record say something the unit did not say,
//!   which is a worse defect than the stale number. Frozen, not
//!   propagated: nothing cites the log for a current count.
//!
//! **The FIGURES in that list are frozen; the PATHS are not.** The
//! first two rows were re-homed from `work/code-quality/` to
//! `work/meter/` in the tracker-wide cut of 2026-09-06, and `C15` on
//! to `work/instr/` when METER closed; the pointers here followed
//! them. A dated record may keep the numbers it reported on the day
//! it reported them — that is what makes it a record — but a
//! pointer that no longer resolves has stopped being a record of
//! anything, which is the same one-home doctrine this paragraph is
//! about, applied to the pointer rather than the count.
//!
//! The cure the three took is the one-home rule above: each points
//! here rather than carrying a count of its own.
//!
//! ## What an undetected swap COSTS, and which half is a theorem
//!
//! The pairs counted above are what the gate cannot tell apart. What
//! that is WORTH is a separate question, and its two halves are not
//! the same kind of claim:
//!
//! * **Rule 1 cannot move it — a theorem, on a premise worth
//!   naming.** It compares per-SCENE triangle totals, and a swap
//!   within one scene permutes the summands of one sum. Permutation
//!   -invariance of a sum is FALSE for `f64`, so the theorem rests
//!   entirely on `SceneTotals::triangles` being `usize`: an integer
//!   sum is exactly invariant, a floating one is not. Its neighbour
//!   in the same struct, `extrapolated_triangles`, is `f64` and does
//!   move in its last bit under this very permutation. Nothing below
//!   asserts rule 1 — an assertion on it could not fail — so the
//!   premise has to be carried by this sentence.
//! * **Rule 2 does not move — a READING of this baseline.** It
//!   compares [`Row::recoverable`], and within every pair the
//!   committed corpus carries the two members' quotients are the same
//!   `f64`. The QUOTIENT is what agrees and what is asserted; the two
//!   cell counts behind it are printed in the failure message to
//!   locate a drift, not asserted, because a corpus where they
//!   differed and the quotient did not would still be a swap rule 2
//!   cannot see. That is a fact about a committed artefact, and a
//!   re-cut can end it, so it is asserted here rather than written
//!   down.
//!
//! `an_undetected_swap_costs_the_gate_nothing_on_the_committed_baseline`
//! puts the consequence the way the gate puts it — the swap is handed
//! to [`compare`] and the [`Report`] must come back empty — and then
//! the equality that is the margin behind it.
//!
//! **The report does not move either, and there is no reported-side
//! figure to threshold** — but the two halves of that are not one
//! argument, for the reason the rule-1 bullet above gives. A swap
//! exchanges two whole rows of one scene, so every aggregate the
//! report folds sees the same multiset: EXACT for the integer sums,
//! and no more than suggestive for the floating ones, where
//! `extrapolated_triangles` is the standing counterexample. That the
//! PRINTED report comes back byte-identical for every pair it was
//! tried on is a separate thing — a measurement over one corpus, which survives in
//! part because that last-bit move dies at the `{:.1}x` the column
//! prints at. `work/instr/C15.md` carries the method.
//!
//! `worst_dev` does reach a reader, through `SceneTotals::total_slack`
//! — which is `measured_triangles / extrapolated_triangles`,
//! triangle-weighted, and NOT the per-row `delta / worst_dev` that
//! shares its name — and `worst_cert` reaches none at all. So what an
//! undetected swap costs is a wrong-face ATTRIBUTION in columns
//! nothing compares, not a moved number anywhere.
//!
//! **Nothing guards that, and it is a choice rather than a
//! constraint.** One report line does read a face ordinal — the
//! worst-realized-aspect line — and a test here could reach it:
//! `tests/cli_contract.rs` runs the binary through
//! `CARGO_BIN_EXE_tess-lint` and reads its stdout, with nothing
//! twinned. What such a guard would pin is WHICH face happens to
//! carry the corpus's worst aspect, a reading that moves on any
//! re-cut for reasons that have nothing to do with this row; and the
//! wrong-face attribution it would be guarding is the defect the pair
//! claims below already carry. So it is left unwritten deliberately,
//! not because it cannot be written.
//!
//! # The sizing census
//!
//! ## What it is for
//!
//! **A re-cut alarm, and the reason every other site can point rather
//! than transcribe.** `docs/TESS-BUDGET.md` carries no current figure
//! from this census: it cites the command and the tests, and the
//! absolutes left in its prose are labelled with the cut each one
//! reads. That is only available because the figures are asserted
//! somewhere — a pointer needs a home to point at, and this is the
//! home. So the census goes RED when a re-cut moves the tour's mesh
//! or its sizing, and the move is read rather than folded in
//! silently.
//!
//! **What it still cannot do is finish the job**, and the residue
//! changed shape rather than going away. A re-cut reds here and
//! leaves the document's LABELLED passages standing. Those stay TRUE,
//! because each names the cut it reads — but nothing re-reads them,
//! and nothing sees a new UNLABELLED absolute arrive. That second
//! half is stated at the head of this file and carries its own row,
//! `work/instr/no-guard-reds-on-an-unlabelled-figure-in-the-budget-doc`.
//!
//! It does not fire on everything a re-cut can move.
//! `docs/TESS-BUDGET.md`'s "Re-cutting the baseline" says what the two
//! censuses between them do and do not read; the short version is that
//! the descriptive per-face columns are read by neither.
//!
//! ## Why the pre-fix block reads as stale when it is not
//!
//! Three readers in a row have compared `docs/TESS-BUDGET.md`'s
//! pre-fix block against this census column by column and read the
//! difference as drift. It is the fix landing, and the two halves
//! separate cleanly:
//!
//! * the columns that describe a SHIPPED SCHEDULE moved by the factors
//!   TESS-SPAN and TESS-SPLIT were built to move them — the tour's
//!   grid went from a whole-patch AM-GM product to a per-knot-span
//!   cell grid at the aspect-capped cell minimizer, which is the grid
//!   the lane actually builds. The whole-patch column moved too, and
//!   that one is a different point selection rather than a smaller
//!   grid (the document's decoder table says why);
//! * the columns that are pure OPTIMA over the certified ellipse —
//!   `opt_cells` and `span_opt_cells` — are schedule-independent, so
//!   over ONE corpus they move only by what the certificates and the
//!   meter's own split-scan resolution do: a finer scan finds cheaper
//!   splits, so an optimum column falls without a face moving.
//!
//! **What that separated was a change of SIZING RULE from everything
//! else, and no more than that.** Corpus growth, certificate changes
//! and the meter's own resolution all move the optima too, so two
//! columns within a few percent said the faces and their bounds were
//! still the block's. It did not by itself say which sizing rule
//! changed: a re-cut taken after a schedule
//! change and the schedule change landing are one event. The merge
//! settles that: TESS-SPLIT (PR #951) took the tour's NURBS cells from
//! 163,182 to 46,102, and 46,102 is what the committed file carries
//! from that cut on.
//!
//! **The numeric form of that argument is a comparison between two
//! NAMED cuts, it lives in `docs/TESS-BUDGET.md` under "The finding",
//! and it is frozen there rather than restated here.** Its second
//! operand is the baseline at one cut in 2026-09, which the document
//! names along with the commit its rows were committed at — a
//! `# tess-budget-cut:` line names the tree the sweep READ, not a
//! tree holding the rows it produced, so the two differ and a
//! re-summer needs both. What the committed file reads NOW is
//! asserted below and nowhere else.
//!
//! **Past tense throughout, because the premise has expired.** The
//! optima half rested on the sized rows still being the block's 64
//! faces, and the corpus has grown past that — the sized-row count is
//! asserted below. So the gap between the two optima columns and the
//! block's now carries corpus growth as well as the certificates and
//! the meter's resolution, and re-taking the comparison against
//! today's columns would separate nothing. It is pinned to its cut
//! and is not re-taken.
//!
//! **A re-cut can also be a CERTIFICATE change, which is the third
//! thing, and the first instance is the one worth naming.** Through
//! the run of re-cuts after TESS-SPLIT's the corpus grew only
//! analytically — rows and triangles and no cells — so `grid_cells`
//! held at 46,102 until CERT-10's re-cut moved four faces' certified
//! bounds and 83 cells with them, to 46,019. `a4eb03ae` is the commit
//! carrying the moved rows, so both figures sum off it and its
//! parent. The four faces:
//! `lily/lily_sepal_a` faces 3 and 7 and the two
//! `twisted_duct_shadow_*` face 4s. Neither growth nor a schedule
//! change. **That is a dated record of one event and not a
//! description of the cuts since** — the tour has since grown SIZED
//! faces, so growth moves cells too now, and the column has moved on
//! several cuts. What it reads on the committed file is asserted
//! below.
//!
//! **The fourth thing moves the OPTIMA and nothing else, and it is not
//! a reading about geometry at all**: the meter's own split scan. Its
//! resolution sets how close `opt_cells` and `span_opt_cells` get to
//! the cheapest grid the same certificates admit, so raising
//! `tess_meter::SPLIT_SCAN_SAMPLES` lowers both columns over a corpus
//! that did not move. **On the re-cut that did it — a dated record of
//! one event, and the four figures are those two cuts', not this
//! file's —** 94,154 to 93,066 and 44,446 to 44,162 over the whole
//! sweep, with `grid_cells` (46,019), `patch_cells` (110,811) and
//! every triangle count identical on both sides. That is cut
//! `aba2625f8f84` to cut `3f55f361b22e`, whose rows were committed at
//! `83479438d` and `715977e6a` — sum off those two, not off the cut
//! SHAs, for the reason given above. A re-cut whose only movers are
//! those two columns is that event and is never a schedule
//! regression.
//!
//! **"Only movers" is a condition this census cannot check, and that
//! re-cut did not meet it.** Nine columns moved on it, not two:
//! `muv`, `mvv`, `mu1`, `mv1`, `worst_cert`, `worst_dev` and
//! `realized_aspect` moved on 8-16 rows
//! each, four days of `crates/` drift folded in by the same cut. This
//! census reads totals — triangles, the four cell columns and the two
//! factors — so all seven are invisible to it, and so is any future
//! set like them. **The row that would have closed this
//! (`tess-lint-ungated-columns-fold-silently`) has landed and did not
//! close it**, which is the thing to read carefully: what landed is
//! `parse` REFUSING what those columns may not say, and what this
//! census needs is a COMPARISON of them across two cuts, which does
//! not exist. `work/instr/tess-lint-re-cut-folds-uncompared-columns`
//! is the row for that. Until it lands the fourth category is a thing
//! a reader has to verify by diffing the file, not a thing this census
//! can certify.
//!
//! ## The retired vocabulary, which is what actually mis-reads
//!
//! The block predates the columns it is read against, and two of its
//! phrases name something else now. **The decoder is one table, in
//! `docs/TESS-BUDGET.md` under "The finding", beside the block it
//! decodes; `tess_meter`'s field docs are the definitions of record
//! for every column in it.** Neither is restated here.
//!
//! What is worth carrying at this site is the trap: **an unqualified
//! "cheapest split" names `opt_cells` in one place and
//! `span_opt_cells` in another**, and dropping the qualifier is the
//! mis-read that put the block's `span_cells` line against
//! `span_opt_cells`.
//!
//! # When these tests fail
//!
//! Neither census is a threshold and no baseline here is a target to
//! preserve; the failure is the product. A re-cut that moves these
//! numbers means the corpus, the schedule or a certified bound moved:
//! read the new number, decide whether it is what you meant, and write
//! it in. The failures exist so that no prose anywhere — `lib.rs`'s
//! paragraph on what rule 4's precondition cannot see,
//! `docs/TESS-BUDGET.md`'s account of the sweep — can go on describing
//! a file it no longer describes.

use std::collections::{BTreeSet, HashMap};

use tess_lint::{
    IDENTITY_COLUMNS, Report, Row, SceneTotals, compare, identity_readings, parse, totals,
};

/// The committed baseline, by path relative to this crate's manifest.
///
/// `include_str!` rather than a runtime read: the crate is a cargo
/// root of its own with no dependencies (`Cargo.toml`), and a missing
/// or moved baseline should be a compile error naming the path, not a
/// test that silently reads nothing. It costs this crate a build-time
/// dependency on a path outside itself, which is the price of the
/// census being checkable at all.
///
/// `k-lint`'s `tests/threshold_provenance.rs` reaches out of its own
/// crate root for the same kind of artefact and does it the other way,
/// with `CARGO_MANIFEST_DIR` and a runtime read. That is not a second
/// convention: its payload is deflate, `include_str!` cannot hold it
/// and that crate has no inflater, so it must stream the file through
/// `gzip -dc` at run time. Text that fits in the binary is embedded;
/// anything else is read. The rule is the payload, not the taste.
const BASELINE: &str = include_str!("../../../docs/tess-budget-data/tess-budget-baseline.csv");

/// One row's identity, keyed for grouping.
///
/// Nothing is transcribed here: the array comes from the crate, and
/// its length is `IDENTITY_COLUMNS.len()`. What this adds is only the
/// scene, because a pair is two rows OF ONE SCENE.
fn key(r: &Row) -> (&str, [String; IDENTITY_COLUMNS.len()]) {
    (r.scene.as_str(), identity_readings(r))
}

/// Rows bucketed under [`key`]: one entry per distinct
/// `(scene, identity)`, holding every row that reads that way.
type Groups<'a> = HashMap<(&'a str, [String; IDENTITY_COLUMNS.len()]), Vec<&'a Row>>;

/// The given rows grouped by [`key`] — the ONE spelling in this file
/// of "rows this CSV cannot tell apart".
///
/// The census below counts these groups; the swap tests read their
/// members. Sharing the grouping is what stops the two from ever
/// disagreeing about which rows those are.
fn groups<'a>(rows: &[&'a Row]) -> Groups<'a> {
    let mut out = Groups::new();
    for &r in rows {
        out.entry(key(r)).or_default().push(r);
    }
    out
}

/// The scenes carrying a sized row.
fn sized_scenes(rows: &[Row]) -> BTreeSet<&str> {
    rows.iter()
        .filter(|r| r.is_sized())
        .map(|r| r.scene.as_str())
        .collect()
}

/// `(pairs, rows in a group of two or more, scenes carrying a pair)`,
/// with the scene names.
fn census(rows: &[&Row]) -> (usize, usize, Vec<String>) {
    let groups = groups(rows);
    let pairs = groups.values().map(|g| g.len() * (g.len() - 1) / 2).sum();
    let in_group = groups.values().filter(|g| g.len() > 1).map(Vec::len).sum();
    let mut scenes: Vec<String> = groups
        .iter()
        .filter(|(_, g)| g.len() > 1)
        .map(|((s, _), _)| (*s).to_string())
        .collect();
    scenes.sort();
    scenes.dedup();
    (pairs, in_group, scenes)
}

/// Every indistinguishable pair among `rows`, each `(lower ordinal,
/// higher ordinal)`, in a stable order.
///
/// The MEMBERS of what [`census`] counts: a group of `k` contributes
/// its `k·(k−1)/2` pairs, off the same [`groups`], so a corpus that
/// moves moves both readings together.
///
/// # Panics
///
/// If there is no such pair. Every claim in this file ranges over the
/// list this returns, so an empty one would pass them all while
/// saying nothing; the refusal is what makes that dependence a
/// failure rather than a silence. It lives here rather than at each
/// caller because one home is the point, and it is advertised here
/// because a caller for whom emptiness were legitimate would
/// otherwise meet it as a surprise.
fn indistinguishable_pairs<'a>(rows: &[&'a Row]) -> Vec<(&'a Row, &'a Row)> {
    let mut pairs: Vec<(&Row, &Row)> = Vec::new();
    for g in groups(rows).values() {
        for (i, &a) in g.iter().enumerate() {
            for &b in &g[i + 1..] {
                pairs.push(if a.face < b.face { (a, b) } else { (b, a) });
            }
        }
    }
    pairs.sort_by(|x, y| {
        (x.0.scene.as_str(), x.0.face, x.1.face).cmp(&(y.0.scene.as_str(), y.0.face, y.1.face))
    });
    // On this corpus it cannot be empty — the census above pins the
    // count, and no number is repeated here.
    assert!(
        !pairs.is_empty(),
        "no indistinguishable pair for the swap-cost claims to be over: they would pass vacuously"
    );
    pairs
}

/// The committed baseline with ONE pair's two MEASUREMENTS exchanged,
/// re-parsed: the undetected swap, in the text a fresh sweep would
/// have written.
///
/// The exchange is made on the CSV text and the result goes back
/// through [`parse`], which is what [`compare`] documents as its
/// input — so nothing here has to reconcile a hand-built `Vec<Row>`
/// against that precondition, and no `Row` is built by hand at all.
/// Face `a` comes back carrying what face `b` measured, with the
/// ordinals left in the ascending order a sweep writes them in — the
/// text a producer would have emitted. That the rows arrive through
/// the parser is the whole reason for the shape; it buys no stronger
/// permutation than relabelling two rows in place would, because
/// `totals` folds a scene through a `BTreeMap` keyed by ordinal and
/// so is permuted identically either way.
fn with_pair_swapped(scene: &str, a: usize, b: usize) -> Vec<Row> {
    let (pa, pb) = (format!("{scene},{a},"), format!("{scene},{b},"));
    let mut lines: Vec<String> = BASELINE.lines().map(str::to_string).collect();
    // The FIRST line under each prefix is the only one: [`parse`]
    // refuses a repeated `(scene, face)`, so re-checking here would be
    // a second reading of a guarantee the corpus already carries — and
    // an assertion nothing could make fail.
    let only = |lines: &[String], p: &str| {
        lines
            .iter()
            .position(|l| l.starts_with(p))
            .expect("the pair's rows are in the text they were parsed from")
    };
    let (ia, ib) = (only(&lines, &pa), only(&lines, &pb));
    let (ma, mb) = (
        lines[ia][pa.len()..].to_string(),
        lines[ib][pb.len()..].to_string(),
    );
    lines[ia] = pa + &mb;
    lines[ib] = pb + &ma;
    parse(&lines.join("\n")).expect("two rows' measurements exchanged still parses")
}

/// The census itself. Every quantity `lib.rs` used to transcribe, and
/// the corpus it is over.
///
/// **One of these is not independently exercisable and it is said
/// rather than hidden**: `all_scenes.len()` is a second reading of the
/// same corpus-wide grouping as `all_pairs`, and `all_pairs` asserts
/// first, so no perturbation reaches the scene count without moving
/// the pair count. It is kept because it is the figure a reader wants
/// beside the pair count, not because it discriminates on its own.
#[test]
fn the_committed_baseline_carries_this_many_indistinguishable_pairs() {
    let rows = parse(BASELINE).expect("the committed baseline parses");
    let all: Vec<&Row> = rows.iter().collect();
    let sized: Vec<&Row> = rows.iter().filter(|r| r.is_sized()).collect();

    // The corpus the census is over.
    assert_eq!(all.len(), 1916, "rows in the committed baseline");
    assert_eq!(sized.len(), 96, "of them sized");
    assert_eq!(
        sized_scenes(&rows).len(),
        15,
        "scenes carrying a sized face"
    );

    // The census over the SIZED rows — the one that matters, because
    // an unsized swap costs rule 2 nothing.
    let (pairs, in_pairs, scenes) = census(&sized);
    assert_eq!(pairs, 69, "indistinguishable pairs among the sized rows");
    assert_eq!(in_pairs, 42, "sized rows sitting in such a pair");
    assert_eq!(
        scenes,
        [
            "duct_adapter/duct_adapter",
            "lofts/loft_prism",
            "lofts/nonuniform_loft",
            "springs/spring_on_a_path",
            "springs/spring_on_a_screw",
            "teapot/teapotvessel",
        ],
        "scenes carrying at least one such pair"
    );

    // …and the same count over every row, which is what the
    // restriction to sized rows is worth: hundreds of times as many,
    // and not one of them reaches a rule.
    //
    // This figure is dominated by ARITHMETIC rather than by geometry,
    // and `impeller` is the clearest case of why. A planar row carries
    // no trim box and no divisions, so every identity column but
    // `chart` reads empty on it — which makes ALL of one scene's
    // planar rows one group, contributing `C(n, 2)` by construction.
    // The impeller's three stops are planar but for the hub's two wall
    // pieces (32, 42 and 62 planar faces), and carry
    // 496 + 861 + 1891 = 3248 such pairs. A number that grows quadratically in a scene's
    // face count is not a budget reading and was never used as one;
    // what it measures is the size of the hole the sized-row census
    // above sits inside.
    let (all_pairs, _, all_scenes) = census(&all);
    assert_eq!(all_pairs, 26_768, "pairs across every row");
    assert_eq!(all_scenes.len(), 89, "scenes carrying one, corpus-wide");
}

/// The other half of the paragraph: WHICH identity entries actually
/// discriminate among the sized rows, which is the honest reading of
/// how big the hole is. The `u` edges of the trim box are constant
/// there; `chart` reads one tag on every scene but `springs`, whose screw
/// has fitted walls, and one tag within any scene; the `v` edges separate
/// only the walls a union cut (the joined teapot's spout), so within a
/// scene the live pair is otherwise `nu`/`nv` alone.
///
/// The split is DERIVED, column by column, from
/// [`tess_lint::identity_readings`] rather than spot-checked, and both
/// sets are named in full, so a column that changes side and an eighth
/// column land here rather than going uncounted.
///
/// **The discriminating list is undiscriminating against a change in
/// the DATA, and it is said rather than hidden**: over a non-empty
/// corpus every column has at least one reading, so the two filters
/// partition [`IDENTITY_COLUMNS`] whatever the rows say, and once the
/// constant list is pinned the discriminating one is the rest of that
/// list in order. No re-cut of the baseline can red it alone. What it
/// still catches is a SOURCE edit — an eighth column, or a column
/// leaving — which lands on one list or the other and reds that one.
#[test]
fn these_identity_entries_discriminate_nothing_among_the_sized_rows() {
    let rows = parse(BASELINE).expect("the committed baseline parses");
    let sized: Vec<&Row> = rows.iter().filter(|r| r.is_sized()).collect();
    assert!(!sized.is_empty(), "the census needs sized rows to be over");

    // Distinct readings per identity column, over the sized rows.
    let distinct: Vec<usize> = (0..IDENTITY_COLUMNS.len())
        .map(|i| {
            let mut v: Vec<String> = sized
                .iter()
                .map(|r| identity_readings(r)[i].clone())
                .collect();
            v.sort_unstable();
            v.dedup();
            v.len()
        })
        .collect();

    let constant: Vec<&str> = IDENTITY_COLUMNS
        .iter()
        .zip(&distinct)
        .filter(|(_, d)| **d == 1)
        .map(|(c, _)| *c)
        .collect();
    let discriminating: Vec<&str> = IDENTITY_COLUMNS
        .iter()
        .zip(&distinct)
        .filter(|(_, d)| **d > 1)
        .map(|(c, _)| *c)
        .collect();

    assert_eq!(
        constant,
        ["u0", "u1"],
        "the identity entries that discriminate NOTHING among the \
         sized rows; readings per column {distinct:?}"
    );
    assert_eq!(
        discriminating,
        ["chart", "v0", "v1", "nu", "nv"],
        "the identity entries that do the separating among the sized \
         rows; readings per column {distinct:?}"
    );
    // What the constant half IS, which is why it is constant: no
    // sized face is trimmed in `u`. The `v` edges are a sub-interval of
    // the unit square's only on the walls that a boolean trimmed or that a
    // screw's end cut, and those are named by scene. The fitted walls are
    // named the same way: `chart` tells one scene's rows from another's
    // there, and no two sized rows of one scene apart.
    let fitted: BTreeSet<&str> = sized
        .iter()
        .filter(|r| r.chart == "approx")
        .map(|r| r.scene.as_str())
        .collect();
    assert_eq!(
        fitted.into_iter().collect::<Vec<_>>(),
        ["springs/spring_on_a_screw"],
        "the scenes with a fitted wall"
    );
    let mut cut = BTreeSet::new();
    for r in &sized {
        let n = r.nurbs.expect("filtered to sized rows");
        let tag = if r.scene == "springs/spring_on_a_screw" {
            "approx"
        } else {
            "nurbs"
        };
        assert_eq!(r.chart, tag, "{} face {}", r.scene, r.face);
        assert_eq!(
            [n.u0, n.u1],
            [0.0, 1.0],
            "the trim box's u edges, {} face {}",
            r.scene,
            r.face
        );
        // A screw's wall is laid on a chart that leans along its straight
        // flank, where the box may start before the wall's own `v` does.
        let leans = tag == "approx";
        assert!(
            (leans || 0.0 <= n.v0) && n.v0 < n.v1 && n.v1 <= 1.0,
            "the trim box's v edges, {} face {}: [{}, {}]",
            r.scene,
            r.face,
            n.v0,
            n.v1
        );
        if [n.v0, n.v1] != [0.0, 1.0] {
            cut.insert(r.scene.as_str());
        }
    }
    assert_eq!(
        cut.into_iter().collect::<Vec<_>>(),
        ["springs/spring_on_a_screw", "teapot/teapotvessel"],
        "the scenes whose sized faces are trimmed in v: the screw's walls, which its \
         ends cut, and the joined teapot's spout walls, which a union cut at the belly"
    );
}

/// The other quantity `lib.rs` used to transcribe: WHICH scenes of
/// the committed corpus gate a re-key, and so how much of it is a
/// scene where one is a NOTE rather than a finding.
///
/// Rule 4's judgement is per SCENE and reads BOTH sides of a
/// comparison — does EITHER carry a sized face. A census is over ONE
/// corpus, so the most it can pin is the baseline's side of that
/// question, and the names below are exactly it: the scenes a fresh
/// sweep re-keys at a FINDING however the fresh side reads, because
/// the committed side alone already gates them. The rest are
/// notes only while the fresh sweep leaves them unsized too — that
/// half is a two-sided reading this file cannot take, and the
/// conversion the day one of them gains a sized face is pinned in
/// `lib.rs` by
/// `a_scene_that_gains_its_first_sized_face_reds_rather_than_notes`.
///
/// **Asserted by NAME rather than by count**, for the reason the pair
/// census asserts its scene list: a count is the weaker pin, and this
/// one is already asserted 130 lines up over an identical predicate
/// over the identical corpus, so a second count here would exercise
/// nothing. The note count is the scene count less the gating list's
/// by construction — every scene is one or the other — so it is
/// arithmetic and is stated in this sentence rather than asserted. An assertion no perturbation can
/// reach is the defect this file exists to keep out of its own
/// numbers, and `scenes.difference(&gating).len()` would have been
/// one.
#[test]
fn the_committed_baseline_gates_a_re_key_in_exactly_these_scenes() {
    let rows = parse(BASELINE).expect("the committed baseline parses");
    let scenes: BTreeSet<&str> = rows.iter().map(|r| r.scene.as_str()).collect();
    let gating: Vec<&str> = sized_scenes(&rows).into_iter().collect();

    // 89 twice in this file, and NOT one figure asserted twice: this
    // is every scene of the corpus, where the pair census's 89 is the
    // scenes carrying an indistinguishable pair among ALL rows. They
    // agree only because every scene currently carries one, and a
    // re-cut can end that without either assertion being wrong.
    assert_eq!(scenes.len(), 89, "scenes in the committed baseline");
    assert_eq!(
        gating,
        [
            "duct_adapter/duct_adapter",
            "lily/lily_leaf_a",
            "lily/lily_sepal_a",
            "lily/lily_sepal_b",
            "lily/lily_sepal_c",
            "lofts/loft_prism",
            "lofts/nonuniform_loft",
            "lofts/twisted_loft",
            "springs/spring_on_a_path",
            "springs/spring_on_a_screw",
            "teapot/teapotvessel",
            "twisted_duct/twisted_duct",
            "twisted_duct_shadow_y/twisted_duct_shadow_y",
            "twisted_duct_shadow_z/twisted_duct_shadow_z",
            "twisted_tube/twisted_tube",
        ],
        "the scenes carrying a sized face, where a re-key is a FINDING; \
         in every other scene of the 89 it is a NOTE"
    );

    // The SCENE-level spelling of "carries a sized face", which cannot
    // share [`Row::is_sized`]'s body: `SceneTotals::recoverable` reads
    // summed cell counts, and those are above zero exactly when some
    // row of the scene is sized only because `parse` admits no cell
    // count below one. That is the crate's argument for having no
    // second counter; it holds by the floor rather than by
    // construction, so it is exercised here over the whole committed
    // corpus rather than left written down.
    let per_scene = totals(&rows);
    let by_totals: Vec<&str> = {
        // `totals` is in tour order; `gating` came out of a `BTreeSet`.
        let mut v: Vec<&str> = per_scene
            .iter()
            .filter(|(_, t)| t.recoverable().is_some())
            .map(|(s, _)| s.as_str())
            .collect();
        v.sort_unstable();
        v
    };
    assert_eq!(
        by_totals, gating,
        "the scene-level and row-level readings of \"carries a sized \
         face\" name the same scenes"
    );
}

/// What an undetected swap costs the GATE, executed rather than
/// argued: each pair the CSV cannot tell apart is swapped in the
/// baseline's own text, re-parsed, handed to [`compare`] as the fresh
/// side, and the [`Report`] must come back empty.
///
/// **Two assertions, over every pair rather than pair by pair**, so a
/// re-cut that moves five of them names five. **Both are reachable**,
/// which is the whole reason they are in this order:
///
/// * the [`Report`] is red exactly when some pair's two recoverable
///   slacks differ by more than [`tess_lint::GROWTH_TOLERANCE`]. A
///   swap presents each member's ratio at the other's ordinal, so the
///   larger of the two always arrives where the smaller was and the
///   one-sided growth test sees it. That is the alarm: a swap has
///   become gate-visible, and `C15`'s cost is no longer zero.
/// * the equality is red as soon as the two ratios differ AT ALL. It
///   is the margin behind the first, and a re-cut that moves a pair
///   sub-tolerance reds this one alone — an early warning that the
///   reading the item rests on has started to go.
///
/// Rule 1 is not asserted anywhere here: it compares per-SCENE
/// triangle totals and a swap permutes the summands of one sum, so no
/// corpus can make it fire and an assertion on it could not fail.
/// The premise that buys that — `SceneTotals::triangles` is `usize`,
/// and an integer sum is exactly permutation-invariant where an
/// `f64` one is not — is stated in this file's module docs, because
/// declining to assert a claim puts the whole weight on the argument
/// for it.
#[test]
fn an_undetected_swap_costs_the_gate_nothing_on_the_committed_baseline() {
    let rows = parse(BASELINE).expect("the committed baseline parses");
    let sized: Vec<&Row> = rows.iter().filter(|r| r.is_sized()).collect();

    // Both readings are collected over EVERY pair before either is
    // asserted, so a re-cut that moves five of them names five. The
    // order of the two asserts is what keeps both reachable: the gate
    // one can only fire past `GROWTH_TOLERANCE`, so a sub-tolerance
    // drift reaches the second and nothing else.
    let (mut visible, mut drifted) = (Vec::new(), Vec::new());
    for (a, b) in indistinguishable_pairs(&sized) {
        let report = compare(&rows, &with_pair_swapped(&a.scene, a.face, b.face));
        if report != Report::default() {
            visible.push(format!(
                "{} faces {}/{}: {report:?}",
                a.scene, a.face, b.face
            ));
        }
        if a.recoverable() != b.recoverable() {
            let (na, nb) = (
                a.nurbs.expect("filtered to sized rows"),
                b.nurbs.expect("filtered to sized rows"),
            );
            drifted.push(format!(
                "{} faces {}/{}: grid_cells/span_opt_cells {}/{} against {}/{}",
                a.scene,
                a.face,
                b.face,
                na.grid_cells,
                na.span_opt_cells,
                nb.grid_cells,
                nb.span_opt_cells
            ));
        }
    }

    assert!(
        visible.is_empty(),
        "swapping these pairs — rows no IDENTITY_COLUMNS entry separates — is no \
         longer invisible to the gate: {visible:#?}"
    );
    // **THE SECOND ALARM, and what it reads today.** It fired first
    // when the teapot's canal briefly had
    // POLYGONAL sections: four pairs then put an outer wall and a BORE
    // wall in one identity group, agreeing on every column while
    // carrying 733 triangles against 658. Flat walls scale without
    // changing shape, so `nu`/`nv` stopped telling the two loops
    // apart.
    //
    // The canal is round again and those pairs are gone, which is the
    // same fact from the other side: a curved wall and a curved bore
    // have different CURVATURE, so the sizing lane gives them
    // different divisions and the identity columns separate them.
    //
    // At the 2026-10-02 cut it read two pairs, faces 5 and 9 of
    // `lily_sepal_b` and of `lily_sepal_c`, the two opposite walls of
    // one blade with different curvature: their identity columns agreed
    // while their certificates and cell counts did not. The sepals have
    // since been rebuilt with fewer faces and carry no such pair.
    //
    // It reads one pair now, faces 3 and 5 of the spring that is swept
    // along a path: two opposite walls of its square wire. Their
    // whole-patch divisions agree (`nu` 2, `nv` 1715) while their per-cell
    // grids do not (2327 cells against 2342). The two slacks are 1.471 and
    // 1.480, 0.6% apart and far inside `GROWTH_TOLERANCE`, which is why
    // the assertion above holds. A pair arriving reds here and is
    // read before it is pinned by name.
    let read = [
        "springs/spring_on_a_path faces 3/5: grid_cells/span_opt_cells 2327/1582 against 2342/1582",
    ];
    assert_eq!(
        drifted, read,
        "the pairs whose two recoverable slacks differ. The swap still costs the \
         gate nothing, but the margin that made it free has gone on these"
    );
}

/// What the `name` column contributes to these pairs: on three scenes,
/// the separation `C15` needs; everywhere else, nothing.
///
/// The join-relevant claim, and it is deliberately NOT "no sized row
/// carries a name": a named row changes nothing until the name tells
/// two rows APART, and it is the pairs that a name would rescue. The
/// producer-side mechanism is already in place — `tess_meter::face_rows`
/// takes a name table and refuses one that misses a face — so this
/// fires the day a scene carrying a pair becomes document-built, and
/// its message is the handover.
///
/// It cannot be satisfied by an absence either way: an empty name on
/// both members is an agreement, and so is one shared name; only a
/// name that SEPARATES them reds it, which is exactly the condition
/// under which `C15` becomes dischargeable for that pair.
///
/// **What another scene does to the join: nothing yet.** It has one
/// regime, the ordinal, on these scenes as on every other, since no rule
/// reads `name`. A pair here that swapped ordinals would still be compared
/// crosswise. A join on names would be a second regime, for the scenes that
/// carry them, beside the ordinal for the rest; `C15` says what the two
/// have to hold.
#[test]
fn the_name_column_separates_these_pairs() {
    let rows = parse(BASELINE).expect("the committed baseline parses");
    let sized: Vec<&Row> = rows.iter().filter(|r| r.is_sized()).collect();

    let separated: Vec<(&str, usize, usize)> = indistinguishable_pairs(&sized)
        .into_iter()
        .filter(|(a, b)| a.name != b.name)
        .map(|(a, b)| (a.scene.as_str(), a.face, b.face))
        .collect();
    let (adapter, others): (Vec<_>, Vec<_>) = separated
        .into_iter()
        .partition(|(scene, ..)| *scene == "duct_adapter/duct_adapter");

    // The pin is POSITIVE rather than empty, so the guard keeps saying
    // something: it names the pairs where `C15` is dischargeable today,
    // and it reds the day one more arrives.
    //
    // The adapter's are its own symmetry, so they are counted: the four
    // walls of each stretch of the loft, outside and in the bore, are
    // quarter turns of one another (6 pairs a stretch), and the square
    // collar's eight flat walls read alike inside and out (28), so
    // 28 + 6 · 6.
    //
    // The teapot's one pair is two lateral walls of the canal spout that
    // it draws joined to its pot: the union cut both at the belly to one
    // `v` interval, so every `IDENTITY_COLUMNS` entry agrees — same
    // `nurbs` chart, same trim box, same divisions — and the walls'
    // `Lateral` roles tell them apart. The spout's other walls are cut to
    // different intervals, which the trim box separates.
    //
    // The screw's one pair is the two walls of its square wire that face
    // up the coil and down it: they are one wall slid along the axis, so
    // every identity column agrees, and their `Lateral` pieces tell them
    // apart.
    //
    // `name` is not an
    // identity column, which is what makes this the `C15` case and not a
    // re-key.
    //
    // Re-keying rule 4 over the rows that carry a name is INSTR's own
    // unit and NOT the demo PR's:
    // `work/instr/C15`.
    assert_eq!(
        (adapter.len(), others),
        (
            64,
            vec![
                ("springs/spring_on_a_screw", 3, 5),
                ("teapot/teapotvessel", 8, 26)
            ]
        ),
        "the pairs `name` separates and no IDENTITY_COLUMNS entry does. A pair \
         ARRIVING here is C15 becoming dischargeable somewhere new; a pair \
         LEAVING is the join having been re-keyed, or a scene having lost its \
         names. Read which, then re-cut"
    );
}

/// How far the `name` column's coverage reaches into the rows the
/// per-face join defect lives on: the scenes carrying BOTH.
///
/// Only a scene whose body arrived from an evaluated document can hand
/// `tess_meter::face_rows` a name table, and the two sets were
/// disjoint until a scene became both. That is a READING of a
/// committed artefact, so it belongs here and not in prose — the same
/// reason every other quantity in this file does.
///
/// **Weaker in its trigger than the pair claim above, deliberately,
/// and its failure set strictly contains that one — which is said
/// rather than hidden.** This reds the moment ANY sized scene becomes
/// document-built, which is the first moment `D201`'s column reaches
/// the ground the defect lives on; the pair claim reds only when a
/// name actually separates two rows nothing else separates, which is
/// the moment `C15` becomes dischargeable. A sized scene carrying no
/// pair can red this one alone, so it is not a restatement; a pair
/// gaining separating names reds both, and both messages are wanted
/// because they ask for different work.
#[test]
fn these_scenes_carry_both_a_sized_row_and_a_name() {
    let rows = parse(BASELINE).expect("the committed baseline parses");
    let sized_scenes = sized_scenes(&rows);
    let named_scenes: BTreeSet<&str> = rows
        .iter()
        .filter(|r| !r.name.is_empty())
        .map(|r| r.scene.as_str())
        .collect();
    assert!(
        !sized_scenes.is_empty() && !named_scenes.is_empty(),
        "both sides of the disjointness must be non-empty for it to say anything"
    );

    let both: Vec<&str> = sized_scenes.intersection(&named_scenes).copied().collect();
    // Positive now, for the reason its sibling above is: the coverage
    // `D201` added has REACHED the rows `C15` is about, on the scenes
    // below. A name arriving here is the weaker signal — a sized scene
    // became document-built — and it is worth its own row because a
    // sized scene carrying no indistinguishable pair reds this and not
    // the pair claim.
    assert_eq!(
        both,
        [
            "duct_adapter/duct_adapter",
            "springs/spring_on_a_screw",
            "teapot/teapotvessel"
        ],
        "the scenes carrying BOTH a sized row and a name: where the two columns \
         overlap today"
    );
}

/// The whole sweep folded as the CLI folds it: one [`SceneTotals`]
/// over every row.
fn sweep(rows: &[Row]) -> SceneTotals {
    let mut t = SceneTotals::default();
    for r in rows {
        t.add(r);
    }
    t
}

/// What the report header prints over the committed baseline, less
/// the two face counts the face-identity census above already pins,
/// plus `opt_cells`, which the header does not print.
///
/// **The two factors are undiscriminating against a change in the
/// DATA, and it is said rather than hidden**: each is a quotient of
/// sums asserted above it, so no perturbation of the baseline reaches
/// a factor without moving a sum first, and the sum reds first. They
/// are not inert — they are taken through [`SceneTotals`]'s own
/// methods, so inverting either method reds its own assertion and no
/// sum (executed, both directions). That is what they guard: the
/// CLI's arithmetic for the two figures the report prints and prose
/// would otherwise copy. They do not add coverage over the CSV.
#[test]
fn the_committed_baseline_sizes_this_much() {
    let rows = parse(BASELINE).expect("the committed baseline parses");
    let t = sweep(&rows);

    // What the Hessian-sized lane carries. The corpus these are over —
    // rows, sized rows, the scenes holding them — is pinned by
    // `the_committed_baseline_carries_this_many_indistinguishable_pairs`
    // above and is deliberately not restated here; the report prints
    // its two percentages from that pair against this one.
    assert_eq!(t.triangles, 441_232, "triangles over the whole sweep");
    assert_eq!(
        t.nurbs_triangles, 313_716,
        "triangles the Hessian-sized faces carry"
    );

    // The grid-cell totals, over the sized rows. `grid_cells` is what
    // the lane built; `patch_cells` is the whole-patch bound as a
    // counterfactual, at the SHIPPED point selection rather than the
    // retired schedule's own (`NurbsColumns::nu` says so); the other
    // two are the optima the same certificates still admit
    // (whole-patch bound / per cell).
    assert_eq!(t.grid_cells, 142_755.0, "grid cells the lane built");
    assert_eq!(t.patch_cells, 133_005.0, "the whole-patch counterfactual");
    assert_eq!(
        t.opt_cells, 118_816.0,
        "cheapest split under the whole-patch bound"
    );
    assert_eq!(
        t.span_opt_cells, 124_553.0,
        "per-cell sizing at the cheapest split in each cell"
    );

    // The two factors the report header prints beside them.
    let held = t.span_held().expect("the sweep has Hessian-sized faces");
    let recoverable = t.recoverable().expect("the sweep has Hessian-sized faces");
    assert!(
        (held - 0.9317).abs() < 5e-4,
        "the held span gain, patch_cells / grid_cells; got {held}"
    );
    assert!(
        (recoverable - 1.1461).abs() < 5e-4,
        "slack still recoverable, grid_cells / span_opt_cells; got {recoverable}"
    );
}

/// How many sized rows sit exactly ON the bound
/// [`tess_lint::parse`] refuses below — `opt_cells > patch_cells`.
///
/// `tess_meter::best_split_scan` seeds its running minimum with the
/// whole-patch schedule, so equality is a READING and not an error:
/// the schedule already is the cheapest split on that face. `lib.rs`'s
/// doc on `the_cheapest_split_never_costs_more_than_the_schedule`
/// argues from how many rows are there, and this is where that count
/// is taken — it is a reading of the committed file, so it is asserted
/// rather than written down.
///
/// **What it discriminates, and what it does not.** It is over the
/// sized rows, whose count is the face-identity census's and is not
/// restated here, so this asserts the numerator alone. What it adds
/// over the four cell sums is the case they cannot see: a face moving
/// ONTO or OFF the bound changes `opt_cells` by its distance from
/// `patch_cells`, which is zero at the crossing, so a crossing in
/// isolation reds here and nowhere else. **No real re-cut is that
/// isolated** — every one so far moved several rows at once and moved
/// the sums too, so in practice this reds alongside them rather than
/// alone. The claim is about what the assertion COVERS, not a
/// prediction about re-cuts.
#[test]
fn the_committed_baseline_meets_the_split_bound_on_this_many_rows() {
    let rows = parse(BASELINE).expect("the committed baseline parses");
    let at_bound: Vec<String> = rows
        .iter()
        .filter(|r| r.is_sized())
        .filter(|r| {
            let n = r.nurbs.expect("filtered to sized rows");
            n.opt_cells == n.patch_cells
        })
        .map(|r| format!("{} face {}", r.scene, r.face))
        .collect();
    assert_eq!(
        at_bound.len(),
        23,
        "sized rows whose whole-patch schedule already is the cheapest split. \
         A row arriving or leaving is a face whose bound or divisions moved; \
         read which, then re-pin: {at_bound:#?}"
    );
}

/// The tests cited elsewhere BY NAME, and the two unequal arms that
/// guard those names.
///
/// **A path citation fails loudly and a name citation does not.** A
/// dead path greps distinctively and a reader looking for the file
/// finds nothing; a renamed test leaves its citing file resolving
/// perfectly, with only the name token rotting, and nothing anywhere
/// reds. So each name is written twice below:
///
/// * as a PATH EXPRESSION in [`Citation::test`], which stops
///   compiling the moment the test is renamed. **This arm covers
///   every citation there is**, wherever it lives, because it does not
///   look at the citing site at all.
/// * as the string in [`Citation::prose`], asserted still present in
///   the citing text. **This arm reaches `docs/TESS-BUDGET.md`
///   alone**, so `prose` is EMPTY on any entry cited only from
///   somewhere it cannot read, and that is a real gap rather than a
///   formality.
///
/// The module docs name what `prose` cannot reach and why — two
/// `tools/tess-lint` Rust sites, which this file must not read as
/// text, and the tracker rows, which are deleted with their program.
///
/// **What neither arm checks** is that a citation still says
/// something TRUE about the test it names, or that a citation added
/// tomorrow was added to this list. They guard the name, which is the
/// half that rots silently.
#[test]
fn the_sites_that_cite_this_census_cite_names_it_has() {
    const BUDGET_DOC: &str = include_str!("../../../docs/TESS-BUDGET.md");

    struct Citation {
        /// The test itself, named as a path expression. Writing it is
        /// the whole of the rename arm.
        test: fn(),
        /// The same name as text, for the prose arm to look for.
        name: &'static str,
        /// The citing prose this file is able to read, `(path, text)`.
        /// EMPTY means every citation of this test is somewhere the
        /// prose arm cannot reach — see this test's docs.
        prose: &'static [(&'static str, &'static str)],
    }

    let cited = [
        Citation {
            test: the_committed_baseline_sizes_this_much,
            name: "the_committed_baseline_sizes_this_much",
            prose: &[("docs/TESS-BUDGET.md", BUDGET_DOC)],
        },
        Citation {
            test: these_scenes_carry_both_a_sized_row_and_a_name,
            name: "these_scenes_carry_both_a_sized_row_and_a_name",
            prose: &[("docs/TESS-BUDGET.md", BUDGET_DOC)],
        },
        Citation {
            test: the_name_column_separates_these_pairs,
            name: "the_name_column_separates_these_pairs",
            prose: &[("docs/TESS-BUDGET.md", BUDGET_DOC)],
        },
        Citation {
            test: the_committed_baseline_meets_the_split_bound_on_this_many_rows,
            name: "the_committed_baseline_meets_the_split_bound_on_this_many_rows",
            // Cited only from `src/lib.rs`, which the prose arm
            // cannot read. The rename arm above still covers it.
            prose: &[],
        },
    ];

    for c in cited {
        // The rename arm is already discharged: it is the path
        // expression in each literal above, which the compiler
        // resolved or did not. This read exists only so `test` is not
        // a field nothing reads.
        let _: fn() = c.test;
        for (path, text) in c.prose {
            assert!(
                text.contains(c.name),
                "{path} no longer spells `{}`. Either the citation moved off the \
                 name or the name moved: re-point the site, or fix this list",
                c.name
            );
        }
    }
}
