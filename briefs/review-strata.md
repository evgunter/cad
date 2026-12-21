**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review);
- `memories/review-and-dependency-policy.md`;
- `memories/refusal-text-is-not-cause.md`;
- `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.**
- Work alone. Read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator.
- Your own probe branch is `embed/strata-review-` followed by six random hex characters you generate now. Open no PR.

## What you are reviewing

**PR 9718, `embed/rest-head-strata`**, at the frozen head `a3a86a0c8b14827e940224b125b4ecded23ac477`:
```
git fetch origin embed/rest-head-strata embed/rest-trim-bound && git checkout --detach a3a86a0c8b
```
- It is stacked on the placement, PR 9713 (`embed/rest-trim-bound`), at that PR's frozen head `2b81a56124`, which it merged. It has not merged main.
- The placement is reviewed as a separate unit, and its fix pass is running now on `embed/rest-trim-bound`. Do not review the placement here. Review this unit's use of it, and this unit's change to `plane_feet`.
- Read the unit's own diff as `git diff 2b81a56124...a3a86a0c8b`. It touches:
  - `crates/topo/src/clearance/part_distance.rs`:
    - `piece_within` and its strata `off_vertex`, `inside_span`, `off_edge`, `on_surface`, `off_surface`;
    - `Stretch`;
    - `plane_feet`, now shared with `by_projection`, with its hull rule changed;
    - the head-cut counter;
    - the removal of the station arm, the plane chart-box arm and `foot_on`;
    - the rows, and the changed test double in `an_edges_heads_end_where_it_leaves_the_level_and_its_rest_runs_between_them`;
  - `crates/topo/src/clearance.rs`: `head_cuts`, `piece_within_of`;
  - `crates/topo/src/near_run_bodies/rows.rs`: the taper rows;
  - `crates/topo/src/rest_rows/rows.rs`: the head-cut count in `report`;
  - `crates/topo/README.md`: the `cell_region` row;
  - `scripts/gates/system-libm-scopes.counts`;
  - `.config/nextest.toml`;
  - `work/embed/a-rests-head-stops-short-where-the-faces-feet-lie-in-a-sliver-beside-its-trim.md`, the section "Built: item 3".

Read all of these:
- the PR body (`gh api repos/evgunter/cad/pulls/9718 --jq .body`; `gh pr` porcelain does not work here);
- `docs/DESIGN.md`'s `[topology.tiers]`, all of it, and especially the rest and its head;
- the work row above, whole: items 1 to 4 and every "Built" section;
- what the head is read for: `within_band_from`, its caller in `clearance.rs`, `rest_census`, and how a head's end becomes the start of a rest;
- `cell_region::near_region_lifted` and `Near`, enough to judge what `Inside` gives this unit.

**Terms.**
- ε is the tolerance (1e-9 m by default), and *the band* is K·ε (K = 10).
- A *rest* is the stretch of an edge past where it first leaves the band of another face. It must read `Clear`, or be read within the band (`InBand`).
- The *head* is the stretch before the rest: the pieces of the edge read as within the *level* of the other face, cut by cut, until the edge leaves it. Where the head ends, the rest begins.
- *A stratum* is a piece of the other face's closure (its vertices, its boundary edges, its surface) against which `piece_within` reads a piece's greatest distance from above, to points decided on the face.

## Claims to falsify

These are the dispatcher's statement of what the PR asserts. They are hypotheses about the tree, not findings; a correction to one is a finding.

**What is at stake.** `piece_within` answers `true` when every point of the piece is within the level of the face. Suppose it answers `true` for a piece some point of which is farther than the level from the face. Then the head runs past where the edge leaves the level, and that stretch is never read as a rest. That is a silent wrong verdict, and a MAJOR: demonstrate it with a body or a fixture. An answer of `false` where `true` holds costs only cuts.

1. **Every stratum bounds the greatest distance from above, to points that are on the face.**
   - `off_vertex`: a straight piece by its ends ("the distance to a point is convex along a line"), a curved one by its enclosure's farthest. Is each a bound from above at every scalar?
   - Is a vertex of the boundary a point of the face's closure in every case the boundary map holds, including a seam vertex, a lone vertex and a vertex of a degenerate edge?
2. **The edge stratum reads only where the feet lie in the span.**
   - `inside_span` is strictly past each end's bracket. Is a foot inside that range a foot on the edge, so that the distance to the edge's carrier there is a distance to a point of the face?
   - **A line**, straight piece: both ends' feet inside the span means every point's foot is (the foot is affine), and the greatest distance is at an end (it is convex). Check both, and the case of a piece parallel to the line.
   - **A line**, curved piece: the mean value of the foot parameter and of the offset `(c − o) × d`. Are both terms there, with the right step and derivative, enclosed outward?
   - **A circle**: the height over its plane, and the radial distance by the mean value (`ρ′ = ρ̂ · c′`).
     - Is the composed distance `sqrt(h² + (ρ − r)²)` a bound from above when both are bounds?
     - What happens near the axis, where `ρ̂` is undefined or `ρ` is small?
     - Is the feet's direction checked inside the arc's sector, not only the full circle?
   - Any other carrier (an ellipse, a spline) gets no edge stratum. Confirm none can reach `Some`.
3. **The surface stratum reads only where the feet are on the face.**
   - `off_surface` gives the distance to the carrier within the level: a straight piece over a plane by its ends, any other by the mean value of each signed form. Is each a bound from above on every point's distance to its foot? And for which carriers is a signed form's value a distance (a plane, a cylinder, a sphere, a cone, a torus; a spline)?
   - The feet are placed `Inside` by the placement. A straight piece over a plane is placed by its projection at no reach (`plane_feet`). Any other piece is placed by itself, at its distance. Does the set the placement reads hold every foot of every point, so that `Inside` means every foot is a point of the face?
   - On a non-plane carrier, is the foot of a point within the level unique, and is it inside the set the placement read?
4. **The `plane_feet` hull rule.** The chord is now read as the hull of the two ends whenever its length is not decided within a factor of two.
   - Does the hull still hold every foot?
   - Does the change alter what `by_projection` (the placement unit's reading) answers? Could it make it answer `Outside` where it answered `Undecided`?
   - Note that the placement's fix pass may move this code. Review it as it stands at this head.
5. **The middle arm.** The middle's distance from above to a vertex, to a line's or circle's foot in its span, or to the station the point door places, plus the piece's reach (`hi(separation(enc, mid))`).
   - Is the station the point door places a point decided on the face, at every outcome it is used on?
   - Is the reach about the middle a bound on every point's distance from the middle?
6. **What was removed was not load-bearing.** The station arm, the plane chart-box arm and `foot_on` are gone. Did any of them decide something the strata now miss? The cost is cuts. A wrong `true` that the old arms did not give is what matters.
7. **The changed test double is honest.** `an_edges_heads_end_where_it_leaves_the_level_and_its_rest_runs_between_them` went red under the strata, and the lane changed its region double rather than the code. The double now places a straight piece's or a point's feet `Inside` where they lie strictly within the square. Does the double now agree with what `near_region_lifted` answers on that square? Does the row still pin what its doc says?
8. **Only a test counter.** The head-cut counter (`probe::head_cut`) is under `#[cfg(test)]`. Confirm that no production path carries mutable global state, and that rows reading it in parallel cannot read each other's counts.
9. **The pins cannot pass empty.**
   - Re-run the author's mutants:
     - the surface arm read without the placement;
     - an edge's span check dropped;
     - "both ends" read on a circle;
     - the Lipschitz arm moved first, which survived.
   - Add your own:
     - `off_vertex` reading the middle in place of the ends;
     - `inside_span` taking the brackets' near sides (not strict);
     - the circle's sector check dropped;
     - the mean value's step term dropped from the curved line case;
     - `Undecided` from the placement read as `Inside`;
     - the `plane_feet` factor of two taken as one, or the hull dropped.
   - Report which rows go red, by name.
10. **Cost, DESIGN and filings.**
    - The pyramid's heads cost about three times as much per cut. Time the new and edited rows alone in the gate profile, against bars of 0.25 s for a row in a file the diff edits and 1 s for any row. The lane reports `walls_parting_shallowly_…` at 0.29 s and 0.30 s, in the slow set.
    - `crates/topo/README.md` is a design page in DESIGN's companion table. The edit to its `cell_region` row describes the placement. Is it a description that moves with the code, or a design choice?
    - `system-libm-scopes.counts`: is the new scope one the gate means to admit?
    - Do the "Built: item 3" section and the PR body say what was measured and no more? The 48 EMBEDCORNER bodies, the taper, and the lens wall.

## Emphasis for the style lane

- **The direction of each bound.** Every stratum is "from above". Does each function's name and doc say which way it bounds, and to what set?
- **One reading, one home.** The strata and the middle arm both read a vertex, an edge foot in its span and a station. Are those read once, or spelled twice? Is `plane_feet` the one home of the projection now?
- **Dead-code gates.** Many items carry `expect(dead_code, reason = "read by the rest ask, wired beside the part ask in a follow-up")`. Is that true of each?

## Runs

Reviewer runs are unique signal only:
- your own probes and mutants;
- the author's mutants, re-run on this head.

State each by its definition in your report, so anyone can re-run it. Your verdict rests on what you run yourself and on the author's listed runs, which you may spot-check. Hosted CI is read by the orchestrator.

How to run:
- **Builds:**
  - Use one `CARGO_TARGET_DIR` outside the checkout (`/home/user/review-target`). A cold build is 16 to 20 minutes, so build once.
  - Gate-profile builds of the sweep tests need `CARGO_BUILD_JOBS=3`, or the compiler is killed for memory.
  - Time rows at the gate's settings, opt level 1 through CI's `CARGO_PROFILE_*` environment. Read `.github/workflows` for the values.
  - One build at a time.
- **Long runs:** launch anything that outlives a 600 s foreground call `setsid`-detached, and poll it in the foreground. Never arm a waiter.
- **Scratch:** keep private scratch in `~/.local/share/cad-work/strata-review/`.
- **Tests:** do not run the slow sets whole. The fast set is `cargo nextest run --profile ci`. The unit's rows: `cargo nextest run -p topo --lib part_distance near_run_bodies rest_rows margin_rows`.
- **The known red:** `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read` is red on main, filed as `work/embed/main-red-the-recourse-roster-has-no-line-for-9654s-collapsed-side-names.md`. It is fixed on main by PR 9715, which this head has not merged. Check only that its failures name PR 9654's two collapsed-side names and nothing of this unit's.
- **rustdoc**, if you change or add docs on a probe: `RUSTDOCFLAGS="-D warnings -A rustdoc::private_intra_doc_links" cargo doc --no-deps --document-private-items -p topo --all-features`.
- **Pushing:** push probes to your own probe branch. Do not push to `embed/rest-head-strata` or `embed/rest-trim-bound`.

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

Begin the report's first line with `STRATA REVIEW` and nothing else identifying.
