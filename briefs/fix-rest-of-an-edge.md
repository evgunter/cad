# Fix pass: the rest of an edge (PR 9669)

You are the implementer of a fix pass. Read `CLAUDE.md`,
`docs/prompts/implementer-discipline.md` in full, then PR 9669 (body
and comments, via `gh api` REST only) and its two reviews, verbatim on
the branch `analysis/second-reviewer/embed-rest-of-an-edge`:
`analysis/second-reviewer/embed/PR-rest-of-an-edge/R1-report.md` and
`R2-report.md`. Their probes are on `embed/rest-of-an-edge-review-35e4ab`
(e11d64fe16, R1) and `embed/rest-of-an-edge-review-fac2b0` (360d3ce4ff,
R2): take what you need, do not merge them.

Work on `embed/rest-of-an-edge` (head 93420ca27d0 or later). Read the
row `work/embed/a-rests-head-stops-short-where-the-faces-feet-lie-in-a-sliver-beside-its-trim.md`
there, section "Decided": it is the design the next units build, and
another lane is building on `embed/rest-trim-bound`, stacked on this
branch. Keep to the items below. Merge-only, never rewrite history; no
`Co-Authored-By` trailer; name no model; do not open a PR. The ask stays
unwired.

## Taken (all must land)

1. **Pin the reading's subject** (R1 M1; R2 MINOR-1, -2, -3). Commit an
   oracle row against the closed-form distance to a plane polygon that
   samples every head and every rest on the fixtures (start from R1's
   `heads_and_rests_against_the_closed_form_distance` and R2's
   `review_every_head_point_is_within_the_head_level_by_exact_distance`).
   Assert rests, `Split::NoRest` and the head level (with its +ε)
   directly, the neck's pinch refused, and the soundness bound with no
   5% slack (a rounding margin only). Each of these mutants goes red on
   a committed row: carrier (plane-cell and station taken without the
   trim test), reach_half, level_band (+ε dropped), norest_always,
   norest_near, rest_on_touch / touch_rest, foot_unclamped, convex_any.
   Fast set where the row fits the 0.25 s bar; a cut-down fast row plus
   the full oracle in the slow set otherwise.
2. **`rests_beside`'s row** (R1 m3, R2 MINOR-4): build the cases its
   comment names and the ones it lacks (both ends shared, a second edge
   between a shared edge's ends, a closed edge on a shared vertex, a
   seam), and correct the comment.
3. **`Split::Rest` carries how each head ended**, and so does the
   census's `RestLine` (R1 N3; the decided design's item 1). The refusal
   mapping (budget, never `Sliver`, after a head stopped on `Cuts` or a
   short `Floor`) lands with the wiring; here, carry the stop and say so
   in the docs.
4. **The stall** (R1 m1, m2; R2 MINOR-5, -6):
   - The refusal it returns names a pair that shares an edge or vertex:
     fix `BandGap`'s doc, its `separation` field doc and both renderers
     (`clearance.rs` and `shell.rs`) so they are true for that pair, or
     give the stall its own refusal if one variant cannot say both.
   - "Idle": a frontier of pairs tied at the least low while work goes
     on must not count as idle (R2 MINOR-5). Make idle mean no progress
     of the reading, and say what that is.
   - `STALL_CUTS`: measure the longest idle-then-decided run over the
     part-ask rows (R1 found 8+ in the fast set and 32 passing
     everything), set the constant from that with a stated margin, and
     pin it with a row; the doc cites the measurement.
   - It lives beside `geom_brep::descent`, the declared home of a
     certify-and-refine stop rule (R1 style): use it if it fits, else say
     in the doc why not and add this loop to its census.
   - The unit item says the stall stops rests that end at `RUN_CUTS`;
     it does not (the pyramid's 4 at s = 1e-6). Correct the item: those
     are row B's case.
5. **Docs and filings** (both): `part_distance`'s module doc (the
   head/rest reading, the stall); `ask`'s doc lists `BandGap`;
   `within_band_from`'s doc names every set (the plane cell decided
   Inside, the segment between two feet) and says each is a set of the
   trimmed face; `.config/nextest.toml`'s slit-ring note (the new time
   and why); the P1 trim row's line cites at this head; "proposed two
   levels" in `rest_rows/rows.rs` (status words, remove).
6. **Scaffolding out of production paths** (both, style): the
   thread-local override inside `head_level`, the `cfg(test)` field on
   `Pair`, the tally in the loop, the `probe` module and "Designer A's
   sign check" in code: move what the measurement rows need behind
   test-only seams outside the production types, or drop what no row
   reads. `rest_census` / `RestLine`: `pub(crate)` or test-only unless a
   consumer outside topo exists. The two ignored measurement rows: one
   row, one report helper. `time_the_part_asks`: name it for what it
   times. The `bounds: quadrature — M5 PR 11` comments (R1): remove if
   they do not apply.
7. **One polyhedron builder** (R2 style): `rest_rows/neck.rs` reuses
   `polyhedron_by_euler_ops::topology` (and `near_run_bodies` if it is
   the same copy).
8. **The share-nothing arm** (R1 style): `share_nothing_rows.rs`'s new
   arm accepts a zero low where its neighbour asks `zero < lo`; make it
   the same, or say in the row why not.

## Argued down (do not do)

- `foot_on`'s copy and its clamp to enclosure middles (R1 style, N2),
  and `station_near`'s order (R2 style): the decided design replaces
  those arms with the three strata.
- `head_level`'s half-ulp (R2 NOTE).
- The repeated `expect(dead_code)` block: per item is narrowest.
- The PR body's claims (DESIGN quote, "Removed", mutant 3, "Rows"):
  the orchestrator's.

## Checks before you report

`scripts/run-gates.sh`; clippy `-D warnings` (topo all-targets with all
features, the lib, the lib with all features, and the lib with no
features, which the `expect`s need); the rustdoc step, which the gates
do not run:
`RUSTDOCFLAGS="-D warnings -A rustdoc::private_intra_doc_links" cargo doc --no-deps --document-private-items -p topo --all-features`;
topo's fast set; the rows you touch at `CAD_TOLERANCE_EPS=1e-6` and
`1e-12` too (CI runs them); the slow rows of the files you edit;
`python3 scripts/work.py lint`. List each mutant and the row that goes red.

## Report

Push, then send the orchestrator (`session_018u3gVFQSECnnYvnvggrF2a`,
`send_message` of the `claude-code-remote` MCP server) a report whose
first line is `9669 FIX PASS <head>`: per item, what changed and where;
the mutant table; the stall measurement; lines changed; checks with
counts; anything not done and why.
