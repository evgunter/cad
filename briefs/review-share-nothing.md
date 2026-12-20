**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review);
- `memories/review-and-dependency-policy.md`;
- `memories/refusal-text-is-not-cause.md`;
- `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.**
- Work alone. Read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator.
- Your own probe branch is `embed/share-nothing-review-` followed by six random hex characters you generate now. Open no PR.

## What you are reviewing

**PR 9629, `embed/share-nothing-parts`**, at the frozen head `7ed4e2f4d9445cd62dd0cbde69032a4e5df0e040`:
```
git fetch origin embed/share-nothing-parts && git checkout --detach 7ed4e2f4d9
```
- Its base is `origin/main` at `faae27bf1ba194400efa93eef22585b6ce47ffbe`.
- The diff is `git diff faae27bf1b...7ed4e2f4d9`. It touches `crates/topo/src/cover.rs` (`bounded_side_loops`), `crates/sweep/tests/band_turn_overrun_fillet_model.rs`, `.config/nextest.toml`, and row files under `work/`.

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

**The change.** In `bounded_side_loops`, a cylinder face whose one loop `closes` in the chart is returned as the loop's bounded side, with no area read. Previously the loop's chart area was signed by a shoelace, and the function returned `None` (the whole turn) unless every image was straight. The PR's argument:
1. A cylinder's chart is unbounded along the axis.
2. So the complement of a non-winding closed loop is unbounded.
3. A face is bounded.
4. Therefore the face is the loop's bounded side, and its window is the loop's span plus chord slack.

## Claims to falsify

These are the dispatcher's statement of what the PR asserts. They are hypotheses about the tree, not findings; a correction to one is a finding.

1. **The topology argument is sound, as the code applies it.** Check each step against the code:
   - What does `closes` establish? Is a loop that `closes` in the chart necessarily non-winding in u, i.e. not a loop that goes once around the turn and returns to its start by the period?
   - Is a cylinder face in this kernel always bounded along the axis by its trim? What carrier or face shape could have one loop that closes while the face is the loop's complement (for example, an annular face held as one loop with a seam traversal, or a face over a cylinder carrier with a stated finite v-extent)?
   - Is the window that results (the loop's span plus chord slack) a superset of the face in u AND in v? How do curved images (Harmonic ellipses, splines) enter the span and the slack?
   - Does `face_window_steps` lift every image so that the span is right on a loop that crosses the seam u = 0 / 2π without winding?
2. **No face is cut short.** Build cylinder faces of your own whose one loop closes and holds curved images, and check that every point of the face lies inside the window `window_of` returns:
   - a loop crossing the seam;
   - a loop that is a thin sliver near the full turn (spanning, say, 2π − 1e-6);
   - a loop whose curved image bulges in u past its ends' span;
   - a loop on a cylinder whose axis is not z;
   - a face built by a boolean in the sweep crate.

   Any face point outside its window is a MAJOR. Run it as a probe, not by inspection.
3. **A crossing is never Embedded.** Build crossing bodies whose crossing lies on a cylinder face this rule now windows: inside the trim, near the trim, and on a curved stretch of the loop. Run each at both scalars and in at least two poses. The PR's brick row tests one point 0.05 rad inside; try closer (1e-4 rad, a few ε) and at a curved image's extreme. Any Embedded on a true crossing is a MAJOR.
4. **The pins cannot pass empty.**
   - `a_brick_across_the_fillet_cylinder_by_its_ruling_crosses_and_one_past_its_trim_is_clear`: re-run the PR's mutant (the window cut 0.1 rad short at the ruling), and add mutants of your own:
     - the cylinder branch returning the full turn (the old behaviour; the brick row should stay green, and the re-baselined row should go red);
     - the window shrunk by the chord slack;
     - the branch applied to every surface kind;
     - the branch skipping `closes`.

     Report which rows go red, by name.
   - The re-baselined row: is it red on main by name, and does it now assert the whole body Embedded at both scalars?
5. **Who else reads this function.** Every caller of `bounded_side_loops` and `bounded_chart_window`, and every reader of `window_of`'s u. Does the narrower window change anything other than the walk (the census, tessellation, the part ask, chart boundaries)? The PR claims the change reaches only `window_of`'s u on a cylinder. Check that claim.
6. **No body main certifies refuses on the head, and nothing is silently slower.**
   - Run topo's and sweep's fast sets (`cargo nextest run --profile ci`) at the head against the base.
   - Spot-check five bodies with cylinder faces from the tour or the sweep rows.
   - Time the new row alone in the gate profile (the `test` job's env in `.github/workflows/ci.yml`). The bars are 0.25 s for an added fast-set row and 1 s for any fast-set row; the PR says 0.86 s.
7. **The not-covered claims.** The cone has no chart channel and keeps its whole turn. The hollows are unchanged. Is each so on the head? Does the PR's account of the cone match `ChartChannels::of`?
8. **Filings.** For the new spindle part-ask row and the edited embed and embedwalk rows: does each say what was measured and no more? Is each band (priority, cost) right by `work/README.md`'s definitions?

## Emphasis for the style lane

- **The argument at the site.** Is the new doc paragraph a proof a reader can check against the code (what `closes` means, why a face is bounded), or an assertion?
- **One rule per surface kind.** Does the cylinder branch read as part of the function's contract, or as a special case bolted on ahead of the general path? Do the `None` list's conditions still read true?
- **The test file.** Read the added row and the re-baselined row in full. Say what you did not read.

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
- **Scratch:** keep private scratch in `~/.local/share/cad-work/share-nothing-review/`.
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
