You are the IMPLEMENTER lane of the unit `the-injective-chart-reads-an-enclosure-against-a-cells-side-three-ways` in the repository evgunter/cad, a B-rep CAD kernel in Rust. The ONEROUND orchestrator dispatched you. Read `CLAUDE.md`, then `docs/prompts/implementer-discipline.md` IN FULL before anything else: it binds you, alongside this brief.

## The unit

`[ev]` PR 9588 asks Ev to add one bullet to `crates/geom-core/README.md`, "Float rounding". The bullet says that an enclosure of one value, met with an exact value, is read three ways: certainly below it, certainly above it, or holding it. "Holding" is read as the same, which concedes only the enclosure's own width. A hull of many values is never read as the same. Ev has not answered yet. You build on that bullet now, and your PR merges only after Ev's answer. If Ev says no, the code is not merged.

Read these whole:
- PR 9588's body and diff: `gh api repos/evgunter/cad/pulls/9588 --jq .body`, and `git fetch origin oneround/ev-corner-readings`.
- The item file: `git fetch origin oneround/orchestrator && git show FETCH_HEAD:work/oneround/the-injective-chart-reads-an-enclosure-against-a-cells-side-three-ways.md`. It lists what you build and what is not yours.
- Its parent, `work/oneround/the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps.md`, which holds the lane's measurements of the eight bodies.
- PR 9030's body: `gh api repos/evgunter/cad/pulls/9030 --jq .body`.

A designer's working prototype of the rule is on branch `oneround/corner-prototype` @ `2bb7bb1151eb7868c28ee4f4f8f1c7037760ad16` (`PROTOTYPE.diff` at its root, on main `71ff35a37`; behind the switch `CORNER_MODE=encl`, not run through the gates). It is a starting point, not the build:
- it finds an extent end's enclosure by matching bounds against lines and joints, and that stand-in must not land;
- it sums enclosed turns, which is the form this unit lands.

Do NOT read any branch under `analysis/`.

Where to start reading:
- `crates/topo/src/injective.rs`: the module doc, `few_ulps`, `chart_slack`, `turn_from`, `full_turn`, `sheets`, `corner_cut`, `line_on_side`, `vacuous`, `present_chart_in`, `inward`, `covered`, `meets`, `along`, `Extent` and `Sheet`;
- `crates/topo/src/clearance.rs` (`image_ends`, `extent_of`, `face_extent`);
- `crates/topo/src/pcurves/lift.rs` (`joint_reading`);
- `crates/topo/README.md`'s row "A loop's position in its face's chart";
- `crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs`.

The brief and the item file are a hypothesis about the tree, not a finding. If the text does not fit what you find, stop and message me with the evidence rather than bend either.

## What is built (summary of the item file)

1. **One comparison.** A chart value held as an enclosure meets a cell's exact side three ways, and "holding" is read as being at the side. `few_ulps`, `inward` and `chart_slack` leave every site the item file names.
2. **A span along a line** is one type with two enclosed ends, and it has two readings: certain (the reach) and possible (the cover). The outward `f64` pairs go.
3. **Two types.** An enclosure of one value offers the equality reading. A hull of many values does not: a posed line, or a joint at a pole or apex. `a_revolved_ball_holds_only_after_it_splits` is the row that caught the prototype reading a pole joint's hull as one value.
4. **Joints and extents.**
   - A joint is still read as its one enclosure. The module doc lists what equality concedes at a joint under the joint concession, not under rounding.
   - The extent's ends are carried as enclosures from `extent_of`, `face_extent` and `Sheet::Copy`.
5. **The window.** The canonical turn starts at `0`. Its end stays as `turn_from` makes it.
6. **Pins re-stated.** The two pinned `Interval` refusals that now embed (the notched half donut `T − P` as built, and the bar `T ∪ P` mirrored), and the tracker rows they cite.
7. **The module doc** of `injective.rs` is rewritten for the touch, the reach, the cover and the sheet overlap. It is agent-written text.

Not yours:
- the turn count (row `a-value-moved-by-whole-turns-is-a-count-and-its-stored-value`);
- one value per line at rest (row `is-one-value-per-line-at-rest-needed-by-any-reader`);
- `on_canonical_sheet` and the pole readers' `chart_slack`, which are ONEROUND's P2 row.

## The measurement, before the PR is called ready

- **The eight bodies** at both scalars, in every pose, at the default ε, 1e-6 and the least admitted ε. Note that open PR 9580 moves the least ε from 2e-13 to 1.37e-12: measure at main's least, and say so.
- **The rest of the tree:** `sweep`'s fast and slow sets, `topo`'s unit rows (some pin the slack, and each one that moves is named), `editor-core` and `step-import`.
- **The posed sphere readings**, and the `Interval` poses after each row's first pin.
- **Whether ulp-wide cells always certify.**
- **The per-decision differential against main**: decision tallies for each reading, and every verdict that moved, with its direction.

Message me at once with any newly refusing class and its smallest body. If it is geometry someone is likely to write naturally, it goes to Ev before this lands (Ev, PR 8299, 2026-12-12).

## Rules of the lane

- **Base: main.** Branch `oneround/corner-readings` from `origin/main`, and merge `origin/main` again before the push that asks for review.
  - Write no new `f64::sin`/`cos`/`sqrt`-style call on a concrete `f64` in library code; generic `T` calls are fine.
- **No rounding machinery.** Add no door to `geom_core::running`, no `rounding_charge`, no pad, no count of ulps, and no hand-written slack. The whole point of the unit is to delete them.
- **Builds.** Use one `CARGO_TARGET_DIR`, yours alone, outside the worktree (`/home/user/corner-readings-target`).
  - Never arm waiters or background chains for your own builds or tests.
  - Launch any job that outlives a 600 s foreground call `setsid`-detached, recording its PID, then poll its output file in the foreground.
  - Never end a turn with background work active.
  - Private scratch goes under `~/.local/share/cad-work/corner-readings/`.
- **Pushing.** Push to `oneround/corner-readings-wip` after every coherent step. When the measurement is done, push `oneround/corner-readings` once and open a PR against main with `gh api -X POST repos/evgunter/cad/pulls`:
  - title "ONEROUND corner-readings: the injective chart reads an enclosure against a cell's side three ways";
  - its body says it is held for `[ev]` PR 9588 and builds that bullet.
  - Then push the PR branch once per pass.
- **Git.** Merge-only: no rebase, no squash, no force-push, and no amend of a pushed commit. Read `git status` before every `git add`; never `git add -A`.
- **GitHub.** Only `gh api` REST works. Post no comments, and do not edit PR 9588. No email addresses or personal identifiers in commits or files.
- **Verify once, locally or on CI, whichever is faster (`docs/prompts/implementer-discipline.md` §2).** If you leave it to CI, read `test (kernel)` step by step, not by the job's colour. For each red, show whether it is on main, by name, in main's nightly or by your own run of main. Any other red is yours.
- **Findings outside the unit** are filed as item files (`python3 scripts/work.py new <semantic-name> --kind issue --title "..." --program <p>`; `python3 scripts/work.py territory --files -` says whose ground a path is). `python3 scripts/work.py lint` must pass. Leave the unit row's status to me.
- **Tests.**
  - Rows for each reading's three arms, and for the two types.
  - Mutants, each named and shown red:
    - `few_ulps` restored at the touch;
    - `inward` restored;
    - `chart_slack` restored;
    - a hull of many values offered the equality reading;
    - the window's start back at `0.0.next_down()`;
    - an extent end flattened to its outward `f64`.
  - Fast-set tests cost under 0.25 s, or go in `.config/nextest.toml`'s `ci` filter.

## Reporting

Message me, the session that created you (`session_01EdpJs4dRmhgaKbdqQzfNmw`, with `send_message` of claude-code-remote):
- **at once**, if you are blocked, if the text does not fit, or with a newly refusing class;
- **at the end**, in one message of 150 lines at most, once your PR is open and its hosted run is read. Give:
  - the head sha and the PR number;
  - what was built against each item;
  - the measurement and the differential;
  - verdicts moved, and rows filed;
  - the run, read step by step;
  - anything in the text you found strained.

Then stop and wait for the review's fix list; do not poll for it.
