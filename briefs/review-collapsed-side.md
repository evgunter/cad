**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review);
- `memories/review-and-dependency-policy.md`;
- `memories/refusal-text-is-not-cause.md`;
- `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.**
- Work alone. Read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator.
- Your own probe branch is `embed/collapsed-side-review-` followed by six random hex characters you generate now. Open no PR.

## What you are reviewing

**PR 9654, `embed/collapsed-side-certificate`**, at the frozen head `e989e91be6d73ec241dd39201266409a975c98b8`:
```
git fetch origin embed/collapsed-side-certificate && git checkout --detach e989e91be6
```
- Its merge base with main is `3c66131e178cb0e3bc6fece7df0c94aa162b9dae`.
- The diff is `git diff 3c66131e17...e989e91be6`. It touches:
  - `crates/topo/src/injective.rs` (most of it), `clearance.rs` and `shell.rs`;
  - `crates/sweep/tests/a_wall_against_itself_at_its_collapsed_side.rs`;
  - an editor-core text row, `.config/nextest.toml` and `docs/predicate-dimension-audit.md`;
  - row files under `work/`.

Read all of these:
- the PR body (`gh api repos/evgunter/cad/pulls/9654 --jq .body`; `gh pr` porcelain does not work here);
- the unit's row, `work/embed/a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate.md`, all of it;
- the EMBEDCHART and EMBEDSMOOTH rows the PR edits;
- `docs/DESIGN.md`'s `[topology.tiers]`, especially a singular point, order zero, and what a self-pair needs.

**Terms.**
- ε is the tolerance (1e-9 m by default), and *the band* is K·ε (K = 10).
- *The embedding question* (`topo::clearance::embedded`) walks pairs of chart cells, including a face against itself (*a self-pair*).
- A *collapsed side* is a side of a NURBS chart that the surface maps to one point V (a pinned corner, a lune's pole). `singular_ends` finds it, and `vertex_at_singular_point` holds V there at the band.

**The change.** Write S − x = t·D near the side, with x = V and t the parameter across the side.
- **Cells apart along the side** (`parted_at_collapse`): D is the hull of S_t over the cell, grown to the side. A plane through x with n = unit(mid D̂x − mid D̂y) must sign D·n Positive on one cell and Negative on the other.
- **A hull meeting itself** (`monotone_at_collapse`): the blown-up chart Φ = (β, γ) = ((S−x)·c, (S−x)·e / (S−x)·c) is one-to-one where its Jacobian is a P-matrix over the rectangle (Gale–Nikaido): D·c > 0, the turn along the side > 0, and det > 0.
- Where it applies: a NURBS chart, exactly one collapsed side for V, and no shared edge in the pair. Elsewhere it refuses `CollapsedChart` as before.

## Claims to falsify

These are the dispatcher's statement of what the PR asserts. They are hypotheses about the tree, not findings; a correction to one is a finding.

1. **The parting plane proves the two cells disjoint.**
   - Does D·n > 0 on one cell and < 0 on the other, with S − x = t·D and t > 0 on both, prove S(cell₁) ∩ S(cell₂) = ∅? Or only that they are disjoint away from x? Both cells reach V, so they share x.
   - What does the walk need from a self-pair at V: disjointness off V, with V conceded at order zero? Is that what `[topology.tiers]` says a self-pair needs?
   - Is the hull D an enclosure of (S − x)/t over the whole cell including t → 0 (where (S − x)/t → S_t at the side)? Is the division by t done soundly, and is t's sign at each end right?
   - Is "D is even in its sign" (the author removed the side's sign as dead code) right, given that t's sign flips with the side's end?
2. **The Gale–Nikaido argument is applied correctly.**
   - Gale–Nikaido gives injectivity on a rectangle (a closed box) when the Jacobian is a P-matrix at every point. Is the P-matrix condition checked over the enclosure of the Jacobian over the WHOLE rectangle, at Interval and at f64 (with what rounding)?
   - Are the diagonals and the determinant each enclosed, and is the determinant's enclosure (not the product of enclosed diagonals) used?
   - Is Φ well defined on the rectangle (the denominator (S−x)·c > 0 everywhere, including at the side)? Is Φ C¹ up to the side, given the division?
   - Does injectivity of Φ imply injectivity of S on the rectangle (is the map S ↦ Φ itself injective there)?
   - Check the Jacobian's entries line by line, including the author's "∂β/∂r = t·(D_r·c) lends its t to ∂γ/∂t" argument.
3. **The preconditions hold.**
   - D ≠ 0 is checked at the cell's middle only. Is a cell where S_t vanishes somewhere else on the side (not at the middle) refused, or could it certify? Build one.
   - Is x one real point (the order-zero concession), and is the band concession applied once?
   - Is the scope gate exact: a NURBS chart, exactly one side for V, no shared edge? What happens on a chart with two collapsed sides, or a side that is collapsed only to within the band?
4. **A fold is never certified.** The must-refuse row is a flat fan folding back on itself. Build your own:
   - a wall that folds back at a small angle (1e-3, 1e-6 rad);
   - a fold that meets the side at a point other than V;
   - a wall that wraps more than a full turn around V;
   - a lune whose two halves cross near the pole;
   - a twisted wall where the turn along the side changes sign inside a cell.

   Run each at f64 and Interval, through both arms. Any certified pair on a true self-crossing is a MAJOR. Also try to reach the gate with a crossing body (the author could not through the loft door; try any other door, or build a body directly).
5. **The pins cannot pass empty.** Re-run the author's mutants M1–M4 and add your own:
   - the determinant dropped (diagonals only);
   - the D-zero check moved to the cell's corner;
   - the plane's normal taken from one cell only;
   - t's sign ignored;
   - the scope gate widened to analytic charts.

   Report which rows go red, by name.
6. **No body main certifies refuses, and nothing is silently slower.**
   - Run topo's, sweep's and editor-core's fast sets at the head against the base (with the gate's RUST_MIN_STACK=8388608), and compare the failure lists by name.
   - Time the new rows alone in the gate profile. The bars are 0.25 s for an added row and 1 s for any row.
   - Spot-check the tour walk on bodies with lofts.
7. **The renamed pins and the waiting rows.** Do the f64 corner and lune pins assert Embedded in every pose at both ε extremes? Do the 9 waiting rows the PR says now pass truly pass on the head?
8. **Filings.** For the closed row and the EMBEDCHART and EMBEDSMOOTH edits: does each say what was measured and no more?

## Emphasis for the style lane

- **The argument at the site.** Do `parted_at_collapse`'s and `monotone_at_collapse`'s docs prove their claims (the blow-up, Gale–Nikaido, the order-zero concession) in a form a reader can check against the code?
- **One rule.** Does the scope gate read as one condition, stated once?
- **The test rows.** Read the three new rows and the sweep file in full. Say what you did not read (injective.rs is very large; say how much of it you read).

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
- **Scratch:** keep private scratch in `~/.local/share/cad-work/collapsed-side-review/`.
- **Tests:** do not run the slow sets whole. The fast set is `cargo nextest run --profile ci`.
- **Pushing:** push probes to your own probe branch. Do not push to `embed/collapsed-side-certificate`.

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
