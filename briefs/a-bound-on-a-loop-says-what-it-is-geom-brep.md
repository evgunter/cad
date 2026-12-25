# `geom-brep`'s integer constants say what happens when they are spent (the gate's PR 2)

**Row:** `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md` (P1), the end of unit 6. PR 1 is PR 10935 (`059eabaa869`): the gate `scripts/gates/work-bound-says-what-it-is.sh`, with `geom-core`, `geom` and `sweep`. Tier M, single full review. Another lane does `topo` (PR 3); the crate list in the gate is one line, and a conflict there is trivial.

## Read first

- The gate's header and its `help_text`: the rule, the five classes, what a site is, its blind spots.
- `briefs/a-bound-on-a-loop-says-what-it-is.md` ("Settled at Stop 1"), and its review and fix brief: `briefs/reports/review-pr-10935.md`, `briefs/fix-a-bound-on-a-loop-says-what-it-is.md`. They say which reasons were found wrong and why, so do not repeat those.
- PR 10935's body and its markers in `crates/geom/src` for the tone: one short reason that a stranger can check.
- What was already read about these numbers: `capscale/the-list.md` on `scalar/cap-switch-scratch` (`39a4a2d2f`), the row's own "Not settled" list, and PR 10833's body (part G, `geom-brep`'s stops). They are evidence, and older than the code: read each site again.

## The work

Add `geom-brep` to `COVERED` and mark every site the gate then names. Put no site in a class that you have not traced to what its caller does when the number is spent: that is the whole value of the marker. In particular:

- **What picks is `construction`, whatever its type.** A depth after which another reading is taken, the first of several, a hull instead of a cell: another number there would build something else.
- **`unspendable` names what ends the loop first**, or says that it always runs in full and what turns on the number.
- **Two at once**: split it where that moves no value, else `construction` with the other half in the reason.
- **`unsettled` names an open row** in `work/`, which the gate checks. A finding (a cap that picks, a number whose reason is wrong) is such a row, filed with its site; it is not mended here.
- A site that the gate cannot read is a fault of the gate: mend it, with a case in its self-test.
- The bold phrase in prose ("Part of the construction, and no cap") goes where a marker takes its place.

**No value moves and nothing changes type.** A `cap` that is still a bare integer stays one; the gate counts them.

**Files that others are changing now:** `pcurve_cache.rs` and `pcurve_cache/projected.rs`, `closed_bound.rs`, `props/quad/` (PRs 10933, 10923, 10920), `edge_wedge.rs`, `dihedral.rs`, `contact.rs`, `harmonic.rs` (PR 10934), `curve_pair/`, `pair_section.rs` (PRs 10905, 10892). Touch the constant's own lines there and nothing around them.

## Checks

The gate and its self-test; the other gates; `cargo check` of `geom-brep` with its tests, `cargo fmt`, the doc gate for the crate, since links in the comments can break it. No test run is asked beyond one fast set of `geom-brep` at the end: the diff is comments. In the body: how many of each class, the bare caps left, each finding with its row, and the sites whose class the older list had otherwise, with why.

Open the draft when the gate is green. I review from there.
