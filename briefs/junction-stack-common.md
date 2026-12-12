# EMBEDCORNER: the two junction units stacked on EMBED's corner-order-up (common to both)

These units come out of the line–arc junction design fork (2026-12-12). Three designers agreed in round 1. Read the three first reports on `embedcorner/design-line-arc-junction-reports` (`reports/A.md`, `B.md`, `C.md`): they carry the code pointers and the measurements.

Read `docs/prompts/implementer-discipline.md` in full before you start. It governs this lane.

## Stacking

- **Base:** EMBED's `embed/corner-order-up` (head `42d8d1c18d` at dispatch), EMBED's unit `work/embed/a-straight-angle-corner-of-one-face-is-read-one-order-up.md`. It reads a straight corner from the line at order two (bend's sign, dip within ε). One designer measured it with main: it turns the 44 Plane/Plane `Crosses` of `a_box_along_a_fillets_line_arc_junction` `Embedded`.
- **Branch** from `origin/embed/corner-order-up`. Never push to it; it is EMBED's.
- When it moves, bring it in by merging (never a rebase). Bring `origin/main` in the same way.
- **Open your PR against `embed/corner-order-up`**, so the diff is yours alone. Say in the body that it stacks there and is retargeted to main once EMBED's unit lands.
- If EMBED's branch has a PR by then, say which one.
- Write in its sign-and-dip form, not in main's rate-times-length levers: PR 8634, stacked on 8537 and 8408, deletes those.

## Measuring

- **The instrument:** EMBEDWALK's gate-log instrument (`embedwalk/budget-remeasure-instrument`: `c35a079c5`, `e8fce50e3`, `d134adc17`), cherry-picked onto a probe branch of yours, MEASUREMENT ONLY. It never goes into the PR.
- **The tests:** `sweep` `a_box_along_a_fillets_line_arc_junction::{a_box_along_the_junction_at_rest, a_box_along_the_junction_turned, a_box_along_an_inflection_ruling}`, at the default ε.
- **Report verdict counts by kind**, before (the base) and after (your head), with every pair that moved.
- **A P0 is open on these bodies** (`work/embedcorner/valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main.md`), and a trace lane is bisecting it. If you see `Crosses` move, report it; do not fix the verdict door.
- **Stop and report** if a verdict moves outside these families, or if the unit needs a decision the design fork did not make.

## Checks and operations

- **`injective.rs` changes, so run `geom-core`'s `certified_endpoint_census`** before you report. CI runs it only on PRs that edit its file. Disposition each new endpoint read at its site, as PRs 8827 and 8843 did, and re-pin.
- Also run topo `injective::`, `tied_vertex` and `tier3`; the lever gates (`scripts/gates/lever-sources.sh`, `lever-doors.sh`, with `scripts/gates/lever-fixtures.counts` set from the gate's reading); `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`; fmt; clippy; and `python3 scripts/work.py lint`.
- **Mutant table:** each new branch off, with what goes red.
- **Builds:** foreground only, never waiters. Launch any job longer than 600 s `setsid`-detached, record its PID, and poll it.
- **Commits:** default identity, plain messages, no trailers. Push after every coherent step.
- **Report** to the orchestrator session (session_013QoYWYZh9ZWmc6J4cNuMUc) with send_message, and put the same in your final message:
  - the PR number;
  - the frozen head;
  - the before/after verdict table;
  - the mutant table;
  - the endpoint census;
  - any row filed.

**Review tier:** single, FULL, on Fable. Claims to falsify:
- each new reading is sound: the side is decided, or taken from a kept fact, before anything is cut;
- no verdict moves outside the named witnesses;
- it composes with the base branch's reading without deciding a fact twice.
