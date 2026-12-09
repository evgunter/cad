# GRAPH — log

- 2026-12-03 — Opened by the CHROME orchestrator, cutting CHROME's one
  program-sized row out on its own (`work/README.md`, Track size): with
  it CHROME stood at 65 of 30. The row moved by `git mv`, id and body
  unchanged. Nothing has been dispatched on it. (CHROME orchestrator)
- 2026-12-05 — Design pass on `the-viewer-has-no-graph-view-of-the-document`
  (GRAPH orchestrator). Two Opus 5.5 designers (labelled A and B), same
  problem statement, no options. First reports agreed on the core: a
  read-only recipe-graph pane beside a flat tree, boxes select, the
  result DAG is the recipe DAG wearing statuses, one-hop navigation
  already shipped (`relations.rs`), and the CHROME nesting row is the
  same question. They split on edge classes, ratified text, editor-core
  and docking. Round 1 (each shown the other's report): crossed on
  three points, converged on seat-derived edge classes. Round 2 (the
  four live points, each side's current argument): converged on the
  text's home (a short G6 clause of product decisions in GUI-DESIGN,
  mechanics in README), crossed again on the rest. Round 3: the
  orchestrator, reading the double swap as close calls, proposed a
  resolution (no named spine, class-weighted straightening with a
  vertical-chain test; seat vocabulary lifted out of `world.rs` inside
  the viewer, no editor-core edit; tabbed with Features by default);
  both accepted. The `[ev]` PR asks graph-pane vs lanes-in-the-tree,
  whether G6 settles the planned tree view, and what "parts" meant.
  Claimed `the-tree-view-nests-a-nodes-inputs-under-its-consumer` from
  CHROME (`git mv`), parented here; it closes on Ev's answer. No units
  are filed until Ev answers the first question.
- 2026-12-05 — Picked up (GRAPH orchestrator). Fable is unavailable
  this sitting and Ev has said to run every lane on Opus 5.5 and to
  skip the experiments: the design pass on
  `the-viewer-has-no-graph-view-of-the-document` goes to two Opus 5.5
  designers (no Fable, no draw, no DESIGN-FORK-LOG row), and reviews
  run on Opus 5.5.
- 2026-12-05 — Ev answered PR 8380 (round 1): the recipe-graph pane;
  the graph replaces the feature tree ("then we don't need to have the
  hard-to-read current view anymore"), with a clickable status and
  perhaps thumbnails; "parts" meant one document's composition.
  Designer A (resumed alone: an elaboration of Ev's ruling, not a new
  fork) inventoried the tree's duties and their new homes; G6 is
  revised on the PR, and three round-2 questions put to Ev (failure
  words in Properties or a popover; thumbnails here or a follow-on;
  a find-node field). Units filed; the X row re-priced and parked on
  the unit that retires the tree. Dispatched now, since neither
  depends on the open questions (stacking rule):
  `graph-seat-class-vocabulary` + `graph-recipe-graph-model` as one
  lane (`graph/seat-class-and-model`; review: single FULL, Opus 5.5 —
  the model's edge-set equality is the correctness at risk) and
  `graph-layered-layout` (`graph/layered-layout`; review: single FULL,
  Opus 5.5 — a hand-rolled layout algorithm). The pane, Properties
  status, tree retirement and cones are parked on PR 8380.
- 2026-12-05 — Ev answered PR 8380 round 2: a failure's words live in
  Properties ("(a) works"); thumbnails are a follow-up (filed
  `graph-node-thumbnails`, P2, so outside this sitting); a find-node
  field, yes (filed `graph-find-node`). G6's text already says what
  these answers say, so it is unchanged. Riding this PR, effective at
  its merge: `graph-pane` and `graph-status-in-properties` open; the
  tree's retirement, cones and find-node re-parked on the units they
  need.
- 2026-12-05 — Ev signed off G6 on PR 8380 ("looks good!"); merged,
  with the nesting row closed as answered. Dispatched
  `graph-status-in-properties` (`graph/status-in-properties`; single
  FULL, Opus 5.5): it moves rather than copies the tree's failure
  words, so G4 holds while the tree still stands. `graph-pane` waits
  for the model and layout lanes to land rather than stacking on them,
  since their APIs can still move in review.
- 2026-12-05 — PR 8403 (`graph-seat-class-vocabulary` +
  `graph-recipe-graph-model`) merged on green CI after a single FULL
  review on Opus 5.5 (mergeable, no MAJOR; two MINORs and the style
  points fixed in one pass, read by the orchestrator). `crate::seatclass`
  replaces `world::reads_as_body` (material / shape / reference;
  `Tool` is a split's plane, so Reference); `crate::graph` gives boxes,
  arrows equal to `Doc::upstream`, and `upstream_cone`/`downstream_cone`.
  Class finding, logged here: a test moved to the slow set by the
  0.25 s rule leaves the property it guards unguarded at the PR gate
  for edits to the code it covers; the fix here was a fast-set guard on
  one small fixture beside the corpus row. Lanes landing a slow corpus
  row should ship that pair.
- 2026-12-05 — PR 8412 (`graph-status-in-properties`) merged on green
  CI. It had a single FULL review on Opus 5.5, verdict mergeable with
  no MAJOR. Seven points were fixed in one pass, which the
  orchestrator read. Class finding, filed on CHROME's slate: a slot's
  note in Properties repeats its node's failure words. Every
  `SlotFault` arm got a disposition there; it is a design question
  about slot notes. The doubling while the tree still stands goes when
  the Features pane is retired.
- 2026-12-05 — PR 8405 (`graph-layered-layout`) merged. First FULL
  review on Opus 5.5 found a MAJOR: the "straight chain" promise held
  only for the shapes its test built, because a reference read could
  bend the chain. The fix pass made solid placement come first across
  the whole layer. A delta review by the same reviewer found it
  mergeable, with two MINORs fixed by the orchestrator: the doc's
  overclaim, and the random test trimmed to 8 cases to stay under the
  fast-set bar. Filed the solid-lane residue (P3). Class note: a test
  whose fixtures avoid the failing configuration by construction (Q3)
  hid the MAJOR. Write layout tests from adversarial shapes as well as
  intended ones.
- 2026-12-05 — Dispatched `graph-pane` (`graph/pane`; review: dual,
  two Opus 5.5 reviewers, because the pane is the user-facing surface
  of a ratified design and it decides how selection, hover and the
  label driver reach the graph, which later units build on). It builds
  on PRs 8403 (model) and 8405 (layout), both merged.
- 2026-12-06 — The machine crashed (a bus error, likely a full disk;
  WSL's df over-reports free space). This program's lanes held about
  110 GB, because seeding each lane's target with
  `cp --reflink=auto` fully copies 21 GB on a filesystem without
  reflinks. Rule for the rest of this track: at most ONE target per
  unit. A reviewer builds only in the finished implementer's clone and
  target, or reads only, and finished lanes are reclaimed at once. PR
  8462 (`graph-pane`) had a dual review on Opus 5.5: both reviewers
  found it mergeable with no MAJOR, and agreed on four MINORs (the
  tab's height, a failed glyph told by colour alone, no refit on
  open, a follow test that cannot see a re-centre). A fix pass is out.
- 2026-12-06 — PR 8462 (`graph-pane`) merged after the dual review's
  fix pass, over a wasm32 clippy red inherited from main (geom-brep,
  f933e28f49), on Ev's ruling in chat ("i don't see how what you're
  doing could possibly have affected geom-brep"). The red is filed
  P0 on ONEROUND's slate. `graph-retire-the-features-pane`,
  `graph-cones-and-focus` and `graph-find-node` are open.
- 2026-12-06 — Dispatched `graph-retire-the-features-pane`
  (`graph/retire-the-tree`; single FULL, Opus 5.5; it reuses the pane
  lane's clone and target) and `graph-cones-and-focus` +
  `graph-find-node` as one lane (`graph/cones-and-find`; single FULL,
  Opus 5.5). The second lane builds nothing locally: CI is its
  compiler, which keeps the shared laptop's disk and CPU flat.
- 2026-12-06 — PR 8536 (`graph-cones-and-focus` + `graph-find-node`)
  merged. Single FULL review: mergeable, no MAJOR. One fix pass:
  - the variable readers now come from the drawn (landed) document;
  - an arrow that skips the selected node is drawn plain in "Around
    the selection", not hidden (G6: an arrow is one read);
  - new rows for the arrow rule's edges, the toggle's refit, find's
    wrap, and the marks against a plain border and dimmed boxes.

  The lane never built locally (CI was its compiler); its clone is
  reclaimed. PR 8538 (`graph-retire-the-features-pane`) is in review.
- 2026-12-06 — PR 8538 (`graph-retire-the-features-pane`) merged: the
  recipe graph replaces the feature tree. It had a single FULL review
  (one MAJOR: on-screen pick prompts still said "in the tree") and one
  fix pass, which:
  - reworded the prompts and added a guard row;
  - capped the graph share so Properties keeps its room at 1280×800,
    and reverted the test-window workarounds;
  - made follow-selection a least pan, not a centring;
  - gave boxes AccessKit names and Tab reach;
  - pointed a poisoned indicator at its cause;
  - spelled row membership once.

  The main row `the-viewer-has-no-graph-view-of-the-document` is closed.
  The lane filed `graph-draws-no-space-node` (P1/M), now dispatched
  (`graph/space-boxes`, single FULL, Opus 5.5, reusing the pane lane's
  clone and target), and `rename-tree-to-nodes` (P3/E). The
  orchestrator filed `the-graph-pane-starts-as-a-sliver` (P2/E).
- 2026-12-06 — Design fork on PR 8567 (`graph-draws-no-space-node`).
  The lane amended G6 to draw `new_space()` reads as Reference arrows.
  Two Opus designers weighed it; one recommended (B), no space arrows,
  and the other (C), every space read as its own arrow class. Each
  adopted the other's position on reconciliation (a double swap again),
  so the orchestrator ruled on the common core, which both final
  answers contain:
  - every node but the world is a box;
  - no arrow for a space read, so G6's arrows stay exactly the
    evaluation DAG and the cones keep their meaning;
  - selecting a space marks its members (`Doc::node_space`), and
    selecting a node marks its space;
  - a space box wears no status.

  The one residual, whether to also draw space reads as a
  non-scheduled arrow class for composition at a glance, goes to Ev on
  the PR. Both designers found, by reading, that `check_acyclic` skips
  space reads; filed on DOCTAIL (P2/E). The PR was reviewed (single
  FULL, mechanics): mergeable, no MAJOR; findings folded into the
  rework.
- 2026-12-06 — Ev answered on PR 8567: "C", as a follow-up. PR 8567
  merged with (B); (C) is filed as `space-reads-drawn-as-their-own-arrow-class`
  (P2/M), blocked on DOCTAIL's cycle-check row.
- 2026-12-06 — **Sitting ends; track handed back `ready`.** Every P0
  and P1 is done. Ev's ask, a graph display of how things compose
  within a document, is met: the recipe graph replaces the feature
  tree, with cones, focus, find, failure status in Properties, and
  spaces as boxes. Merged: PRs 8380 (G6), 8403, 8405, 8412, 8462, 8536,
  8538, 8567.

  Tail for a successor:
  - `the-graph-pane-starts-as-a-sliver` (P2/E; probably a dock-design
    question for Ev: the graph is capped at 0.14 of the stack);
  - `graph-node-thumbnails` (P2/H);
  - `space-reads-drawn-as-their-own-arrow-class` (P2/M, blocked);
  - `rename-tree-to-nodes` (P3/E);
  - `a-long-solid-arrow-from-a-chains-base-bends-the-chain` (P3).

  Every lane's clone and target are reclaimed. Lessons from this
  sitting:
  - On this shared laptop a full disk crashed the machine. Keep one
    target per unit; reviewers read only or reuse the implementer's
    target; a CI-only lane (no local build at all) worked well for an
    M unit.
  - Two design forks each ended in a double position swap when the
    designers saw each other's case. Both times the orchestrator ruled
    on the shared core and put the residue to Ev.
- 2026-12-07 — (TESSLANE orchestrator) A note from another program: PR 8567's `new_space()` row reds the render lane. `crates/viewer/examples/r1_gallery_probe.rs` (the "real gallery opens in the viewer" step of `render.yml`) counted every row not `RowStatus::Ok` as a violation, so the row `status_of` now gives a space (`NoResult`) failed two gallery assembly documents on the first render to contain the merge (run 47729953391, on `tesslane/rectangle-faces`). Fixed on `tesslane/gallery-probe-reads-a-space-row`: the probe reads `NoResult` as clean, as `tree::has_faults` does. Nothing is owed here; an example the per-PR gate compiles and never runs is where the next row status would be missed the same way.
