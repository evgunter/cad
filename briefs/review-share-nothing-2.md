**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review);
- `memories/review-and-dependency-policy.md`;
- `memories/refusal-text-is-not-cause.md`;
- `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.**
- Work alone. Read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator.
- Your own probe branch is `embed/share-nothing-review2-` followed by six random hex characters you generate now. Open no PR.

## What you are reviewing

**PR 9629, `embed/share-nothing-parts`**, at the frozen head `f05ff0a34281a8555f41a21685b458589eb63465`:
```
git fetch origin embed/share-nothing-parts && git checkout --detach f05ff0a342
```
- Its merge base with `origin/main` is `90e3bf07e6d670288f851081878a8beb2ce40359`.
- The diff is `git diff 90e3bf07e6...f05ff0a342`. It touches:
  - `crates/topo/src/cover.rs` (`bounded_side_loops`, `curved_piece_slack` and its rows);
  - `crates/topo/src/clearance/cylinder_window_rows.rs`;
  - `crates/sweep/tests/band_turn_overrun_fillet_model.rs`;
  - row files under `work/`.

You review **the whole unit as it stands on this head**, not a delta. An earlier head was reviewed once; do not read that review. An earlier head was also red in hosted CI for a soundness defect, described below so you know what was fixed, not so you stop there.

Read all of these:
- the PR body (`gh api repos/evgunter/cad/pulls/9629 --jq .body`; `gh pr` porcelain does not work here);
- the unit's row on the head, `work/embed/two-faces-sharing-nothing-52-bands-apart-across-a-sliver-arc-are-not-parted-by-the-cell-walk.md`, all of it;
- the rows the PR files or edits;
- `docs/DESIGN.md`'s `[topology.tiers]`;
- `crates/topo/README.md` on the walk's window, if it describes one.

**Terms.**
- ε is the tolerance (1e-9 m by default), and *the band* is K·ε (K = 10).
- *The embedding question* (`topo::clearance::embedded`) asks whether a finished body's surface meets itself. It walks pairs of cells (chart rectangles) of pairs of faces.
- A face's **walk window** (`window_of`) is the chart rectangle its cells are cut from.
- The walk's soundness rests on the window holding every point of the face: a point of the face outside the window is never read by any cell.

**The change.**
- **Before (main).** `bounded_side_loops` decides whether a face on a periodic chart is its one loop's bounded side by signing the loop's chart area (a shoelace) against the face's sense. It refused (`None`, the whole turn) unless every image was straight. A fillet cylinder whose loop holds a Harmonic ellipse therefore kept its whole turn, and the walk refused on the depth budget.
- **The head.** The same reading, with curved harmonic images now enclosed:
  - a straight image adds its ends to the polygon;
  - a curved harmonic image adds the ends of 16 equal pieces, plus `curved_piece_slack` per piece (a bound on the area between piece and chord);
  - the side is decided only where `(along_sense − 2·Σslack)` is structurally positive, and otherwise the result is `None`.
- **The slack argument** (the author's):
  - the piece-plus-chord path lies in the piece's `chart_box`;
  - so |area| ≤ (w_x/2)·Var_y(path) ≤ w_x·Var_y(piece);
  - Var_y(piece) ≤ (√(a_y² + b_y²) + |l_y|)·|Δt|;
  - the lesser axis is taken.
- **The defect fixed in between.** An intermediate head presumed any cylinder face whose loop closes is the bounded side ("a face is bounded"). The `cyl_wall_sheet` fixture's wall keeps sense true over a clockwise loop (the complement), so crossing walls read Holds (`clearance::depth_rows::walls_read_through_a_motion_are_parted_as_built_in_place`). The author reports that some fixtures were built the same way: `set_sheet_sense` cannot read an ellipse loop, so tilted "kept" cases were the complement encoding.
- **Scope.** The reading is generic, so torus, sphere and sheet faces with curved harmonic loops are now decided too, where main refused them.

## Claims to falsify

These are the dispatcher's statement of what the PR asserts. They are hypotheses about the tree, not findings; a correction to one is a finding.

1. **The slack bound holds as coded.**
   - Check `curved_piece_slack` against the argument above, line by line:
     - is `chart_box` an enclosure of the piece in the coordinates the shoelace uses (after any lift across the seam)?
     - is the rate bound right for every `Channel` kind (`Channel::rates`: an angle, a conic, any other)?
     - which axis is the x of ∮(x − x_mid) dy?
     - is the factor of 2 between "area" and "twice the area" applied consistently?
   - Then try to break it numerically: pieces with a large linear term, a near-degenerate ellipse, a span over a turn, a piece whose chart image self-intersects.
   - A piece whose true area from its chord exceeds its slack is a MAJOR.
2. **The decision is sound in both scalars.**
   - At Interval, does an enclosure decide only over the whole enclosure?
   - At f64, the author says the decision "decides on rounded values, the existing convention for the straight polygon". Is a wrong side reachable at f64 by rounding where the margin is thin: a sliver face, or a loop with nearly cancelling area? What does a wrong side cost? (A window that misses the face is a soundness MAJOR at either scalar.)
   - Is the `structure_positive` reading right for f64?
3. **No face is cut short, on any chart this now reaches.** Build faces of your own on the cylinder, the torus, the sphere and the sheet, whose one loop holds curved harmonic images, both bounded and complement-encoded. For each, check that every point of the face lies inside `window_of`'s window. Include:
   - a loop crossing the seam;
   - a sliver near the full turn;
   - a curved image bulging past its ends' span;
   - a non-z axis;
   - a face built by a boolean in the sweep crate.

   Check the side by your own means (sample the face, or read its sense and winding yourself), not by the door. Run it as a probe.
4. **A crossing is never Embedded.** Build crossing bodies whose crossing lies on a face this rule now windows (cylinder, and at least one torus or sphere face), at both scalars and in two poses, inside the trim, near it (1e-4 rad, a few ε) and at a curved image's extreme. Re-run `clearance::depth_rows::walls_read_through_a_motion_are_parted_as_built_in_place` and its neighbours in the slow set. Any Embedded on a true crossing is a MAJOR.
5. **The fixtures are what they say.** In `cylinder_window_rows.rs`, is each "bounded" face truly bounded, and each complement truly the complement, by a reading independent of `bounded_side_loops`? Is the winding check (65 samples per image) a sound side reading for these loops? Do the brick rows' and the re-baselined row's bodies have faces whose sense the door reads right, by your own check?
6. **The pins cannot pass empty.** Re-run the author's mutants ("trust", "straight", "noslack") and add your own:
   - the slack halved;
   - the piece count 16 → 2;
   - the sense ignored;
   - the decision taken on `along_sense` alone;
   - `chart_box` replaced by the piece's ends' box.

   The author says "noslack" survives every window row. Is there a row (a sliver thinner than a piece's sagitta) that would catch it, and is its absence a test gap? Report which rows go red, by name.
7. **Who reads this function.** Every caller of `bounded_side_loops`, `bounded_chart_window` and `chart_boundary`, and every reader of `window_of`. The torus face cover and `chart_boundary`'s along-domain now decide faces main refused. Does anything other than the walk change (the census, tessellation, the part ask, booleans)? Name each by file:line, and say whether it is sound with a narrower domain.
8. **No body main certifies refuses on the head, and nothing is silently slower.**
   - Run topo's and sweep's fast sets (`cargo nextest run --profile ci`) at the head against the base, and compare the failure lists by name.
   - Spot-check five bodies with torus or sphere faces from the tour or the sweep rows.
   - Time the new rows alone in the gate profile (the `test` job's env in `.github/workflows/ci.yml`). The bars are 0.25 s for an added fast-set row and 1 s for any fast-set row.
9. **Filings.** For the rows the PR files or edits: does each say what was measured and no more? Is each band right by `work/README.md`'s definitions?

## Emphasis for the style lane

- **The argument at the site.** Is the slack bound's doc a proof a reader can check against the code?
- **One rule per chart.** Does `bounded_side_loops` now read as one rule, with no carrier special case?
- **The test file.** Read `cylinder_window_rows.rs` and the slack rows in full. Say what you did not read.

## Runs

Reviewer runs are unique signal only:
- your own probes and mutants;
- the author's mutant, re-run on this head.

State each by its definition in your report, so anyone can re-run it. Your verdict rests on what you run yourself and on the author's listed runs, which you may spot-check. Hosted CI is read by the orchestrator.

How to run:
- **Builds:**
  - Use one `CARGO_TARGET_DIR` outside the checkout (`/home/user/review-target`). A cold build is 16 to 20 minutes, so build once.
  - Gate-profile builds of the sweep tests need `CARGO_BUILD_JOBS=3`, or the compiler is killed for memory.
  - One build at a time.
- **Long runs:** launch anything that outlives a 600 s foreground call `setsid`-detached, and poll it in the foreground. Never arm a waiter.
- **Scratch:** keep private scratch in `~/.local/share/cad-work/share-nothing-review2/`.
- **Tests:** do not run the slow sets whole. The fast set is `cargo nextest run --profile ci`.
- **Pushing:** push probes to your own probe branch. Do not push to `embed/share-nothing-parts`.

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
