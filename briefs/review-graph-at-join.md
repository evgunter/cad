**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review);
- `memories/review-and-dependency-policy.md`;
- `memories/refusal-text-is-not-cause.md`;
- `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.**
- Work alone. Read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator.
- Your own probe branch is `embed/graph-at-join-review-` followed by six random hex characters you generate now. Open no PR.

## What you are reviewing

**PR 9679, `embed/section-edge-graph-at-join`**, at the frozen head `4de44b4752b`:
```
git fetch origin embed/section-edge-graph-at-join && git checkout --detach 4de44b4752b
```
- Its merge base with main is `c06d756d19a`. Read the unit's own diff as `git diff c06d756d19a...4de44b4752b`; the branch also carries merges of main.
- It touches `crates/topo/src/injective.rs` (`CarrierLaps`, `edge_piece`, `graph_pieces`, `junction`, `Params::lap` / `Params::nearest`, `Along::under_graph`, the rows `injective::carrier_lap_rows`), one sweep row in `crates/sweep/tests/germ_sphere_torus_placements.rs`, `.config/nextest.toml`, and a row file under `work/embed/`.

Read all of these:
- the PR body (`gh api repos/evgunter/cad/pulls/9679 --jq .body`; `gh pr` porcelain does not work here);
- the work row for the sphere against a torus under `work/embed/` (the one the diff edits), its section "The graph at the join";
- PR 9647's body (`gh api repos/evgunter/cad/pulls/9647 --jq .body`): the lap fix this unit follows, and how a section chart's laps (`Lap::width`, the deck shift) are read;
- the parts of `docs/DESIGN.md` that govern the graph separator and the injectivity certificate (`rg -n 'graph' docs/DESIGN.md` is a start).

**Terms.**
- ε is the tolerance (1e-9 m by default), and *the band* is K·ε (K = 10).
- A *closed edge* has one vertex at both ends. Its *join* is where its parameter span ends and starts again.
- A *graph piece* is a run of an edge that is a graph over a direction (its derivative advances one way along it), which lets a separator be offered over it. A wrongly offered one certifies a separator that does not hold, and that is a silent wrong `Embedded`.
- *Laps*: the carrier at `t + n·w` is read as the carrier at `t`, where `w` is the span's width and `n` a whole number of laps.

## Claims to falsify

These are the dispatcher's statement of what the PR asserts. They are hypotheses about the tree, not findings; a correction to one is a finding.

1. **`CarrierLaps` encloses the edge over an unwrapped range.** For every range within ±2 laps, `enclosure`, `deriv` and `eval` hold the edge's true points and derivatives.
   - The join closes only to the vertex's tolerance, not exactly. Does a reading across it hold the points on both sides? Is anything that needs the gap read as if it were zero?
   - Is each cut rounded outward at f64 and at Interval, so a part holds every parameter of its lap? Try ranges that end exactly at a lap boundary, and spans far from 0 where `n·w` rounds.
   - A range past ±2 laps refuses. Does every caller read that refusal as a refusal, never as a value (the whole line, the whole space)?
   - A reading that misses a true point or derivative is a MAJOR. Demonstrate it with a value.
2. **No graph is offered through a join that is not one.** `deriv` across a kink holds both sides' derivatives, so an advance is read only where both agree.
   - Can `graph_slope`, `graph_pieces` or `junction` read an advance across a cusp, or across a kink whose sides go opposite ways along the direction?
   - Are the middle point, the roots and the junction all read through `CarrierLaps`, with none still reading the bare carrier past its span?
3. **"Closed" is decided correctly.** `edge_piece`'s cyclic run now serves any closed edge. What decides `closed`, vertex identity or geometry? Build cases:
   - an open edge whose two distinct vertices coincide within tolerance;
   - a seam edge;
   - a closed edge whose carrier is a periodic NURBS;
   - a closed conic, which must be read as before (`span: None`).
4. **`Params::lap` is right where it is read.** A zero's parameters on a closed spline repeat by `w`, not by a turn (`Params::nearest`), and that feeds `Along::under_graph`.
   - Can a wrong lap count a zero as under a graph piece when it is not? That direction is unsound; the other is a refusal.
   - The author's `params_nolap` mutant leaves every row green, and the ring still reads `Embedded`. Is the PR body's account of that true: that `Params::lap` only widens completeness? Is a construction site unpinned by any row acceptable here?
5. **Nothing else moves.** Conics and open edges read exactly as before. A chart's `Lap` and `CarrierLaps` are two lap vocabularies: is each used only where it applies, and is either a copy of the other?
6. **The pins cannot pass empty.**
   - Re-run the author's six mutants (`seam_conic`, `noshift`, `one_side`, `nospan`, `turn`, `params_nolap`; the PR body defines each).
   - Add your own:
     - the join's gap read as zero, wherever the code uses it;
     - the cut rounded inward;
     - the ±2-lap refusal removed;
     - `closed` read from geometry instead of the vertex, or the other way round, whichever the code does not do;
     - `deriv` hulling only the lap that holds the range's start.
   - Report which rows go red, by name.
7. **The ring.** Is `Embedded` the right answer for the ring's section edge? Check it by an independent reading, not by the certificate: for example, sample the section and its neighbours densely. The row runs 540 s; run it only if a claim needs it, and say if you do.
8. **Cost and filings.**
   - Time the new topo rows alone in the gate profile. The bars are 0.25 s for an added row and 1 s for any row.
   - Is the ring row in the slow set with its time?
   - Does the work row say what was measured and no more?

## Emphasis for the style lane

- **The argument at the site.** Does `CarrierLaps`' doc prove that each reading encloses, in a form a reader can check against the code? Is its paragraph on "closed" true of every edge the code reads as closed?
- **Two lap vocabularies.** The chart's `Lap` and `CarrierLaps`. Q1 applies.
- **`injective.rs` is very large.** Say how much of it you read, and read the parts the diff touches in full.

## Runs

Reviewer runs are unique signal only:
- your own probes and mutants;
- the author's mutants, re-run on this head.

State each by its definition in your report, so anyone can re-run it. Your verdict rests on what you run yourself and on the author's listed runs, which you may spot-check. Hosted CI is read by the orchestrator.

How to run:
- **Builds:**
  - Use one `CARGO_TARGET_DIR` outside the checkout (`/home/user/review-target`). A cold build is 16 to 20 minutes, so build once.
  - Gate-profile builds of the sweep tests need `CARGO_BUILD_JOBS=3`, or the compiler is killed for memory.
  - One build at a time.
- **Long runs:** launch anything that outlives a 600 s foreground call `setsid`-detached, and poll it in the foreground. Never arm a waiter.
- **Scratch:** keep private scratch in `~/.local/share/cad-work/graph-at-join-review/`.
- **Tests:** do not run the slow sets whole. The fast set is `cargo nextest run --profile ci`. The topo rows: `cargo nextest run -p topo --lib injective::carrier_lap_rows`.
- **rustdoc**, if you change or add docs on a probe: `RUSTDOCFLAGS="-D warnings -A rustdoc::private_intra_doc_links" cargo doc --no-deps --document-private-items -p topo --all-features`.
- **Pushing:** push probes to your own probe branch. Do not push to `embed/section-edge-graph-at-join`.

## The report

Send it to the orchestrator with the `send_message` tool of the `claude-code-remote` MCP server (`session_id: session_018u3gVFQSECnnYvnvggrF2a`), in at most 200 lines, then end your turn.

**Never name your model**, in the report or in a commit, and put no `Co-Authored-By` trailer on a commit.

The report carries:
- a **verdict** on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings:
  - each claim above answered: held, falsified, or could not tell;
  - each MAJOR marked DEMONSTRATED (a red probe, a mutant gone red or surviving, a measured wrong value) or BY-INSPECTION;
  - for each finding, its defect class: code, test gap, contract or API, or doc or claim only;
- a **`## Style`** section in the form the style-lane document sets:
  - for each item: file and line, two to five sentences, and `sure` / `likely` / `unsure`; no proposed fixes; the long tail included;
  - say which of its questions you actually exercised;
- **spec deviations**: the ones the author reported, and any it did not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each scored 1 to 5 with one line of evidence;
- **what you executed** as against what you only read, and the wall-clock time the review took.

Begin the report's first line with `9679 REVIEW` and nothing else identifying.
