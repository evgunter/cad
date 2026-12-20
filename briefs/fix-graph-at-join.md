# Fix pass: the graph at the join (PR 9679)

You are the implementer of a fix pass. Read `CLAUDE.md` and
`docs/prompts/implementer-discipline.md` in full. Then read PR 9679 (body
and comments, via `gh api` REST only) and its two reviews, verbatim on the
branch `analysis/second-reviewer/embed-graph-at-join`:
`analysis/second-reviewer/embed/PR-graph-at-join/R1-report.md` and
`R2-report.md`. Their probes are on `embed/graph-at-join-review-dbb15d`
(3a2091b4d4) and `embed/graph-at-join-review-31cc02` (3a74c4b129). Take
what you need from them; do not merge them.

Work on `embed/section-edge-graph-at-join` (head fed0546f94 or later; main
is merged there). Another lane is tracing the strut on a branch stacked on
this one; it will merge your work. Read PR 9647's body: its lap fix made a
lap "one width, enclosed outward", and this unit's main finding is that
contract not being kept.

Keep to the items below. Merge only, never rewrite history; no
`Co-Authored-By` trailer; name no model; do not open a PR.

## Taken (all must land)

1. **The lap arithmetic encloses** (R1 M1, R2 M1 and m3; both reviews' S1).
   - A closed carrier's span width has one home, enclosed outward as
     `at(t1) − at(t0)`, the form `Pieces::lap` / `Lap::width` reads. Share
     the home with the chart's lap if one function can say both; if not,
     say at the site why the two cannot share it.
   - `CarrierLaps::parts` cuts every lap a range may touch: the lap count
     is decided so a range within rounding of a lap boundary gets both
     laps' parts, never neither. Each cut moves by n times the enclosed
     width, outward.
   - `edge_piece`'s float `+ width` and `Params::lap`'s float width are
     replaced by the same enclosed width. Fix `edge_piece`'s comment that
     `t0 + width` rounds a step past the end; on the ring's span it rounds
     short.
   - Rows, on fixtures with a NONZERO join gap (for example 1e-9), at
     f64 and Interval:
     - a range starting exactly where `edge_piece` starts its first
       lap-1 piece holds both sides of the join;
     - a point a lap on at `(t0 + 2w).next_down()` reads its own lap's
       point;
     - the cusp one ulp before the join reads no graph.
     Use R1's p6 and p7 and R2's `probe_a_range_just_past_the_join_holds_the_start`.
     Each goes red on the frozen head's `parts`.
   - Enclosure assertions bound the width, not only overlap (`meets`), so
     a row goes red when the enclosure degrades to the whole line (R1 S9,
     R2 S7).
   - Rewrite `CarrierLaps`' doc so its argument (which laps are cut, and
     why none is missed) can be checked against the code.
2. **`graph_pieces` reads the carrier through `CarrierLaps` everywhere**
   (R1 m2, R2 m1): the direction of choice at `unit(vmid(carrier.deriv(middle)))`
   too. Build `CarrierLaps` once per call, not once in `edge_piece` and
   again in `graph_pieces` (R2 S10). Pin it with R1's p4 or R2's
   `probe_bare_carrier_past_the_span` as a row.
3. **The join's gap** (R1 m1, R2 m2). The graph's argument
   (`Psi::corner_value`'s mean-value step, `under_graph`) needs γ
   continuous on a piece, and through a closed spline's join γ steps by up
   to the join's gap. Two edges meeting at a vertex within tolerance are
   handled by `Junction`'s hull.
   - Preferred: read the join as a junction of the edge with itself,
     through the same hull, so the step is held wherever it lies.
   - If that cannot be done soundly in this unit: list the closed
     spline's join in the module's ε concessions, under DESIGN's vertex
     residual ("A side, and the order it is read at"), and file a P1 row
     for the uniform reading.
   - Either way, a row with a nonzero gap reads the right answer or
     refuses. Say in the report which you did and why.
4. **Pins for what survives** (R1 m3 and m4, R2 n1, n2 and n4):
   - `Params::lap`'s construction: a row in which the curve zero's lap
     changes an answer (a zero at the join under a graph piece). If no
     row can, say why in the report, and file a row naming what would.
   - `closed`: an open edge whose two distinct vertices coincide is read
     on its span, not cyclically, pinned by a row.
   - The ±2-lap bound: state its reason at the site, or remove it if
     nothing needs it.
5. **A refusal is a refusal** (R1 n2 and S13, R2 n4 and S11). `parts`
   already returns `Option`; let the readers return the refusal to their
   callers rather than flattening it to the whole line, so nothing takes
   `pmid` of a refused read. Where a caller's contract is a value, say at
   the site what the refusal means there.
6. **Style:**
   - One fold for `enclosure`, `deriv` and `eval`, with no `span: None`
     special case beside `parts`' own (R1 S3, R2 S8).
   - One conic test, read by `CarrierLaps::of` and the `Params` sites
     (R1 S4, R2 S9).
   - Names: "lap" means one thing. Rename the others (R1 S2).
   - The stale conic-premise docs: `graphs_of`, `Params`, `iso_params`
     (R1 S6).
   - The ring row shares its build with its neighbour (R2 S12).
7. **File** the pre-existing `periodic: true` on every curve zero, whatever
   its carrier (R1 n3, R2 n2), as a row on EMBED's slate (`python3
   scripts/work.py new …`): a spline zero without `lap` is moved by ±2π,
   which can put it under a piece it is not on once a span exceeds a turn.
   Band it by what a probe shows: P1 if you can reach a wrong answer,
   else P2 with the probe named.

## Argued down (do not do)

- R1 n1 and R2 n5 as findings: a point at some lap boundaries refuses, and
  a lapped point read at 0.1·w gives a whole-space `deriv`. Both are
  conservative. Re-measure both after item 1 and report what they read.

## Checks before you report

- `scripts/run-gates.sh`.
- clippy `-D warnings` on topo (all targets, all features) and on sweep's
  tests.
- The rustdoc step, which the gates do not run:
  `RUSTDOCFLAGS="-D warnings -A rustdoc::private_intra_doc_links" cargo doc --no-deps --document-private-items -p topo --all-features`.
- topo's fast set, and `injective::` whole.
- The rows you touch at `CAD_TOLERANCE_EPS=1e-6` and `1e-12` too.
- Every row you add under the 0.25 s bar alone, or in the slow set with
  its time.
- `python3 scripts/work.py lint`.
- Re-run the ring row (`germ_sphere_torus_placements::the_rings_solid_is_embedded_through_its_sections_join`,
  about 540 s, `setsid`-detached and polled) and report its verdict and
  time.
- List each mutant and the rows that go red, the reviews' surviving ones
  included (`params_nolap`, `no_refusal` / `nolimit`, `closed_geom`).

Builds: one `CARGO_TARGET_DIR` of your own, outside the checkout; gate-profile
sweep builds need `CARGO_BUILD_JOBS=3`. Launch anything that outlives a
600 s foreground call `setsid`-detached and poll it in the foreground. Never
arm a waiter.

## Report

Push, then send the orchestrator (`session_018u3gVFQSECnnYvnvggrF2a`,
`send_message` of the `claude-code-remote` MCP server) a report whose
first line is `9679 FIX PASS <head>`. Include:
- per item, what changed and where;
- the mutant table;
- item 3's choice and why;
- lines changed;
- checks, with counts;
- anything not done, and why.
