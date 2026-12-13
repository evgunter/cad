# Delta read: anchor-place (PR 9047), second fix pass

You wrote the second review of PR 9047, at head `68f8b03c043`. Now read the fix pass made off your review.

**Range: `68f8b03c043..ceefec7c30`** on the PR's branch. The head is frozen: `git fetch origin && git checkout ceefec7c30`.

Re-read `docs/prompts/reviewer-style-lane.md` before you start.

## What to answer

1. **Each item on the fix list below.** Is it TAKEN as stated, or is the author's different form at least as good as the letter?
   - Where the item was a defect, show the fix with a mutant, a plant or a row that goes red without it (DEMONSTRATED), or say BY-INSPECTION.
   - A2 was taken by inlining. Re-run your plant C against the head, and say whether B and D are now named wherever the gate is stated.
2. **The merges in the range.** What did each write beyond the automatic merge? Use `t=$(git merge-tree --write-tree M^1 M^2 | head -1); git diff $t M`.
   - Main's merge resolved three conflicts by hand: `scripts/conic_centre_census.py`, `scripts/gates/conic-centre-reads.sh` and `system-libm-scopes.counts`. Check that each resolution kept both sides' checks.
3. **Does the fix pass mint a fresh instance of what it closes?** This is the style lane's last stance bullet.
4. **The hosted run on the head** (CI 49133907068), read at the step level.
5. **Anything your review raised that neither the fix list nor the author's report addresses.**

## Rules

- **Verdict** on the ladder: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS.
- **Findings** are MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION.
- **Style** goes in a `## Style` section with sure / likely / unsure.
- **Length:** ≤120 lines.
- **Rows:** a row worth keeping is pushed to `boxfinish/review-anchor-place-2-delta`, with a doc line saying what it pins and which mutant reds it.
- **Working space:** a private `CARGO_TARGET_DIR` outside the checkout, and a private scratch directory.
- **Long jobs:** launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end a turn with a job running.
- **Reporting:**
  - ONE report, through the `send_message` tool of the claude-code-remote MCP server, to session_id `session_013QoYWYDafoXFXBkoDoWM5w`.
  - Do not name your model.
  - Commits carry no Co-Authored-By trailer, no model names and no email addresses.

## The orchestrator's fix list (sent 16:05Z), verbatim

(BOXFINISH orchestrator) anchor-place, PR 9047: the second review of head 68f8b03c043 is in, APPROVE-WITH-FIXES with no MAJOR. Here is the ONE fix list. Every item is DEMONSTRATED unless marked.

A. The gate's reach. Your class fix reds an unannotated slide call only in a scope that carries no `#[expect(clippy::disallowed_methods)]`. The reviewer planted four calls under the ci.yml lint step (`bash -eo pipefail`, three-crate scope):
- A: another crate's fresh scope. Red, exit 101.
- B: inside geom-brep `props/curved.rs` `require_one_chart_branch`, which already carries a conic-centre expect. Exit 0.
- C: a third caller of the private wrapper `topo::props::face_anchored` (the wrapper holds the slide's expect), reading `frame.origin()`. Exit 0.
- D: a call under `#[cfg(not(feature = "probe"))]`, which the `--all-features` pass never compiles. Exit 0.
With B, C and D planted, all four script gates stay green.

A1. Make every sentence say what the gate holds: a call in a scope with no expect of its own. Name B, C and D as its blind spots, and examples and demos/tour as undenied. The sentences:
- the ledger's "Where it is held" (real.rs, about line 2366);
- clippy.toml 49-55;
- the `AnchorPlace` doc;
- ci.yml's step comment;
- the closed ONEHOME row's entry.

A2. Close C, the one hole that is this unit's own. No later caller can reach the slid datum through `face_anchored` past the expect. Either inline it at its callers, each carrying its own expect and reason, or make its result unusable for a place read by its type. Your choice; say which, and add a plant row or a selftest plant that reds it. If neither is possible, argue it.

A3. B and D are a class: the expect is fn-scoped, and `--all-features` never compiles a `cfg(not(feature))` arm. That holds for every listed path, not only libm. `work/oneround/the-system-libm-gates-do-not-hold-a-scope-by-what-it-covers.md` holds it for libm alone. File ONE row on the owner of clippy.toml/ci.yml's lint step (`work.py territory`), P3, E or M as you judge, naming:
- every listed path, with B and D;
- the reader door's `#[expect]`s (PR 8457, which has the same fn-scoped shape);
- a pointer to the libm row.
Do not fix it here.

B. Doc and body.
- B1 (M2): `anchor_rows::an_anchor_with_no_readable_place_slides_as_it_would_with_no_door` claims a red it never gives. Its poisoned ends are not finite, so it stays green under the raw-bracket mutant. Correct the doc. Merge `origin/boxfinish/review-anchor-place-2` @ e11d1549e0: its row `an_uncertified_coordinate_with_finite_ends_is_kept` is the red.
- B2 (M3): the PR body's "The gate's one red is main's" is stale. The torus row passed in the slow set on 68f8b03c043. Rewrite it for the final head's run.
- B3 (N3, by inspection): the leak's wording. The closed-form route reaches `rounding_bound` with lane None at Interval and Sym<Interval>; lane-free is reached where the quad lane is None (f64, Probe, the duals). Fix the sentence on the row and the body.
- B4 (N1, by inspection): `geom-core/src/spline/compose/tensor.rs` (about 666-709) re-enters a certified coefficient's `lo()` as a common shift. Add it to the points-are-chosen row's list. In the third sweep's stated blind spot, say it cannot see an END read.

C. Friction (M4): the unforced first clippy pass costs every PR about 2 min of lint. The lint job went from 9.5-13.7 min to 15.1 min, the first over 15, though it is not this run's critical path. Keep the class fix. Add the measured figures to the CI-latency row on CIW's slate if one exists; otherwise file one there at P4 with the numbers. Do not work around it here.

D. Style (likely/sure). `scripts/conic_centre_census.py`'s hand-grown exclusion list (SYSTEM_LIBM, frame mints, now ANCHOR_PLACE; 51-54, 109) is a fresh instance of a hand-written census. Open PRs 9004, 8459 and 8457 each add listed paths and will have to grow it. File it on the script's owner at P3 with that list. Do not restructure it here.

E. Merge origin/main and report what the merge wrote beyond the automatic merge. Poll the hosted run to conclusion in the foreground. Then send ONE report:
- the head;
- the run by step;
- per item, TAKEN / ARGUED with one line;
- the rows filed;
- A2's plant result.
The second reviewer then reads the delta.

## The author's report (17:01Z), verbatim

anchor-place SECOND FIX-PASS REPORT. PR 9047 head ceefec7c30, FROZEN. `gate ok` GREEN (CI 49133907068).

RUN BY STEP: change filter ✓; lint ✓ (16:27→16:39, 12.5 min, unforced gating pass first); test(kernel) ✓; test(app) ✓; slow set ✓ (83/83, the torus near-miss row passes, 31.8 s); demos tour+wild ✓; tour walk 1e-12 ✓; sym instrument ✓; python ✓; viewer wasm32 ✓; corrupt input ✓; mesh budget ✓; tools ✓; step fixtures ✓; interval backend ✓.

MERGES:
- origin/boxfinish/review-anchor-place-2 @ e11d1549e0 merged clean.
- origin/main: three conflicts, resolved by hand; nothing else written beyond the automatic merge.
  - scripts/conic_centre_census.py: the self-test's OK line is main's, with my clause "a conic-centre read whose note names an anchor_place reason" added. My ANCHOR_PLACE exclusion survived main's new centres census.
  - scripts/gates/conic-centre-reads.sh: header = main's base-pin paragraph + my unforced-gating paragraph; gate_ok = main's base-pin structure with my wording; self-test line = main's with my two plants named.
  - system-libm-scopes.counts: main's offset_axial 4 + my props.rs line (now 4, see A2).
  Gate and self-test green after.

A1 TAKEN. Every sentence stating the gate now says what it holds (a use in a scope that carries no disallowed_methods expect of its own) and names its blind spots: B (under an expect written for another path), D (a cfg(not(feature)) arm the --all-features pass never compiles), and examples and demos/tour, which deny nothing. Places: ledger "Where it is held", clippy.toml comment, AnchorPlace doc, ci.yml step comment, closed ONEHOME row, PR body item 6.

A2 TAKEN, by INLINING. face_anchored is gone. closed_form_of and rounding_bound each call loops_anchor + surface_anchored_at under their own STATEMENT-scoped #[expect] on the `let`, which also keeps B out of those two functions. closed_form_of's reason gives the same-set argument; rounding_bound's says "NOT admitted" and names its row. Scope count for props.rs 3→4.
PLANT (through the lint step's extracted run block, SCOPE=-p topo, bash -eo pipefail): a third caller in topo::props doing loops_anchor + surface_anchored_at and returning frame.origin() → exit 101, "use of a disallowed method geom_brep::surface_anchored_at" at the planted line. Restored after.

A3 TAKEN, filed on CIW (owner of ci.yml's lint step; work.py territory assigns clippy.toml to no program): work/ciw/a-disallowed-methods-expect-covers-its-whole-scope-and-all-features-never-compiles-a-not-feature-arm.md, P3 M. Names every listed path with B and D, the reader door's expects (PR 8457), and points at ONEROUND's libm row. Not fixed here.

B1 TAKEN. The row's doc no longer claims the uncertified red, says why (non-finite ends are kept first), and points at review-2's an_uncertified_coordinate_with_finite_ends_is_kept, now merged.
B2 TAKEN. The body's "one red is main's" is replaced by "The gate on the final head" for ceefec7c30: the torus row passes in the slow set.
B3 TAKEN in row and body. rounding_bound is reached wherever the walk holds no quad lane: f64, Probe and the duals, and on the closed-form route at Interval and Sym<Interval>; the leak is live at those two, the only scalars where a place is read.
B4 TAKEN. tensor.rs ~666–709 (a certified lo() re-entered as Interval::point(center), a shift-invariant residual) added to points-are-chosen; the third sweep's blind spot now names an END read.
C TAKEN, figures added to CIW's existing lint-time row (the-lint-jobs-gates-step-scans-the-tree-64-times-…): 9.5–13.7 → 15.1 min, ~2 min per PR, not critical path; class fix kept. This run's lint was 12.5 min.
D TAKEN, filed on CIW (CIW holds the 8965 census rule; territory gives the script no owner): work/ciw/the-conic-centre-census-sets-other-censuses-paths-aside-by-a-hand-written-list.md, P3 E, naming PRs 9004, 8459, 8457. Not restructured.

ROWS FILED: the two CIW rows above. Updated: CIW lint-time row (figures), BOXFINISH rounding-bound row (reach, inline), points-are-chosen (tensor.rs), ONEHOME closed row (gate sentence).
RUN LOCALLY: geom-brep anchor_rows + wiring_rows 10/10; topo shell_reference_rows + door census 13/13; every scripts/gates/*.sh green (GATE_BASE=origin/main); conic-centre-reads and conic census self-tests OK; topo clippy -D warnings (all features, targets) clean; work.py lint ok.
No background jobs. Holding at ceefec7c30.
