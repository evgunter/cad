You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11065, at the FROZEN HEAD that your prompt names, against its merge base with main (`git merge-base origin/main <head>`).

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The kernel certifies a document over a box of parameters: it runs once on numbers (the nominal, `f64`) and once on enclosures (the box), and a leaf of the box certifies only where both runs leave the same record of decisions and the box leaves nothing undecided. A finish joins two edges on one curve at a vertex that is no corner. At `f64` it knew them for one curve by equal numbers, which an enclosure cannot tell, so over a box it measured one edge against the other. The PR makes an edge's carrier one statement of a curve, shared by address, with how it is read (along or back, and which end of an ellipse's seam), and the join asks for the statement.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom-brep/src/stated_curve.rs`, whole. In `crates/topo/src/boolean/edge_join.rs`: the module doc, `Piece`, `carried_far`, `carried_by_bits`, `one_carrier`, `joined_spec`, `short_of_a_turn`. In `crates/topo/src/chord_join.rs`: `SectionConic`, `seamed_across`, `section_conic`, `chord_arc`, `oriented_arc`, `along_edge_spec`. `near_turns`, `moved` and `run_end` in `crates/geom-core/src/period.rs`; `Ellipse::seam_across` and `half_turned`.
- F31 and F39 in `docs/predicate-dimension-audit.md`; ERROR-DESIGN's E6.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11065 --jq .body`, `gh api repos/evgunter/cad/issues/11065/comments`), the row that it closes and the two that it files.

This brief and the body are both hypotheses. Correcting either is a finding. Most of the 205 files change only by `.into()` or by a match through the new type: skim them for the one that does more, and read the rest properly.

## Claims to falsify

1. **Two carriers that share a statement are one curve at the parameters `param_of` names**, for every kind and every `Reading`: run back, half turned, both, and compositions in either order; at `f64`, over an interval, at a dual and at `Sym`.
2. **`carried_far` never carries a join that is none.** A line, a conic and a spiric are said to pass each point once in a turn, so the vertex is one place on the curve and nothing is compared. The two edges only end at one VERTEX, whose own point is within the band of each. Look at: a conic so small or so flat that half a turn is within the band; a spiric near its figure eight or at its limb; two pieces that cover the same side of the vertex; a pair whose far end lies more than a turn on; the closed join. A spline needs exactly one parameter: a closed periodic cubic whose two pieces name the vertex a turn apart; a net that passes the vertex twice.
3. **`near_turns` over a box**: a parameter that is wide, or half a turn off. What does the join answer where it gives none, and is that on the record?
4. **No `f64` answer moves, except where a join that walked now carries.** The old rule wanted equal bits at the vertex and the new one does not. Count the joins whose far parameter differs from the merge base's over a randomized set of cuts, splits and Booleans, and by how much. Can a carried far parameter be worse than the walked one, for an edge whose stored parameters were read with an error?
5. **The two runs hold the fact alike.** No door keeps or drops a statement by a value: `EdgeCurve::carrier_as_read`, `Restated::image`, `reversed`, the re-seam, `along_edge_spec`'s line beside a spline, `chord_spec` with and without a reading handed in, the offset doors, the shell, the graft, a STEP import, a copy-out of a dual, a revalued or replayed body (does a store or a memo hand one run a curve that the other states anew?). A pose where the box carries and the witness walks, or the reverse, is a MAJOR.
6. **`Restated`'s images.** One image for each statement: can two edges that share a statement need two images (a stretch that differs, a refusal at one, a surface re-keyed), and can an address be reused by a new statement while the map lives?
7. **`SectionConic` now holds two carriers**, `carrier` and `arcs`. `seamed_across` reads the end off `carrier` and answers from `arcs`, so it is right once and wrong if asked again of its own answer. Is it ever? Would a type that holds one of the two be better?
8. **The *Not yet*.** `carried_by_bits` stays behind the statement. Is the table of what still needs it right, and is anything carried by bits that the row does not name (an imported body, an offset door)?
9. **The rows go red** for what the body's table says. One row is said to have been run under no mutant.

**Weigh in the style lane:** Q1 (does a reader of "one curve" exist already: `same_content`, `Restatement`, the section table's component), Q2 (doc comments, the module doc of `edge_join.rs`, README's clause 3), Q4 (`impl Into<StatedCurve>` at two doors and a bare `StatedCurve` at others; `Deref` to `Curve3`: can a caller drop a statement by accident, by `.clone()` on the deref or `.curve().clone()`, and does anything say so?), Q5.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending. sweep's whole test binary takes 8.6 GB to build: write a probe as a test of its own.
- What is enough: the reading; a randomized hunt for claims 1, 2 and 4; for claim 5 the reading of every door, and a driven pose for each door where the reading leaves a doubt; the mutants that you find worth it. Don't run whole suites: the author runs them.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/one-statement` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
