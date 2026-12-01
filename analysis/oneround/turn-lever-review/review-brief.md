You are a REVIEWER lane for the ONEROUND program of this repository (a B-rep CAD kernel in Rust). The ONEROUND orchestrator (cloud session `session_01EdpJs4dRmhgaKbdqQzfNmw`) dispatched you; report to it with the `send_message` tool, and to nobody else. Do NOT look at any other session with the session tools, for any reason. Do NOT spawn a helper subagent on a model other than your own, and name in your report any helper you do use and what it did.

THE UNIT: PR 7262, branch `oneround/turn-lever`, FROZEN at head `0c48bcead962d9c4b9359a988d6e3c202b9dd84c` (review exactly that commit, whatever is pushed later). Its base is `main`; its merge base with main is `82e3e4aff63d863e02570bf32cb3c7dc9cf30c63` (main as the head last merged it; main has moved 81 commits since and the PR now conflicts with it: do not merge main, and no hosted run will exist on this head, so your own runs are the evidence). The unit's own change is the head against that merge base: 145 files, +11,460 −711, of which 122 files under `crates/` and `scripts/` at +2,208 −711 (the rest is the unit's analysis under `analysis/oneround/turn-lever/` and three tracker rows). Its row is `work/oneround/a-turns-lever-is-read-from-below-for-every-caller.md` (the spec, with the re-scoping to "step 1" recorded in it and in `work/oneround/log.md`: grep `turn-lever` and `7619`). GitHub is reachable through `gh api` REST only (`gh api "repos/evgunter/cad/commits/<sha>/check-runs?per_page=100"`, `…/actions/jobs/<id>/logs`); read the PR's body with `gh api repos/evgunter/cad/pulls/7262 --jq .body`.

ANOTHER REVIEWER IS READING THE SAME HEAD AT THE SAME TIME, with this same brief. Until your own report is delivered you must not fetch, check out or read any branch whose name starts `oneround/turn-lever-review`, other than your own, nor that reviewer's scratch files, CI artifacts or PR comments. If you glimpse any of it by accident, say so in your report.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the stance, the eight questions, what findings look like; note its warning that a fix for a structural finding tends to mint a fresh instance of the defect it closes); `crates/geom-core/README.md`, the section "Float rounding", the bullets on a verdict's lever arm and the consumed extent, on main AND as two open text PRs change them: PR 7619 (branch `oneround/ev-lever-two-sided`: "a lever is known from both sides", approved by the owner; this unit is its STEP 1, the two-sided rule with no README change; step 2, levering a definite sign from the line a turn is about, is a later unit) and PR 7948 (branch `oneround/ev-definite-sign`: `git diff origin/main...origin/oneround/ev-definite-sign -- crates/geom-core/README.md`; its decision is approved by the owner and its wording is with the owner); the row; the PR body.

BACKGROUND, AND WHAT IS ASKED OF YOU ABOVE ALL. PR 7948's text, in short: a verdict over an extent is a claim about a function on it, a point's stand-off (its distance from the other carrier). A Zero says every point stands within the band; a definite sign says every point stands past it on one side; "apart" says some known point does, and proves no sign. A tilt times the cover's far distance from the site the datum is read at is the half-width of an interval about what the datum reads there: it proves claims about EVERY point (a Zero where the reading plus that width stays in the band; a definite sign where the reading less that width stays past it). A tilt times a length is one point's own stand-off only where that point is known to stand at that length from the LINE the turn is about and to move squarely across the other carrier. The counter-example that produced the text: a 100 × 1 plane strip hinged on its long side turns by θ; its far vertex from the hinge's middle is 50 away along the hinge, yet no point of it stands more than θ·1 off the other plane; a definite sign levered at 50·θ is false of the face. This unit was specified before that text, and by its own report its bound from below is "the distance from the carrier's middle point (not the edge's line) to the farthest stored boundary vertex of the two faces and the carrier's ends". Levering from the line is step 2 and is not this unit's to build. What IS this unit's: **for every one of its nine decisions say which claim the verdict is acted on as (every point, or apart at a known point), what the bound from below and the bound from above each bound, and whether the unit serves any verdict that main refused or serves differently** (a definite sign newly served at the bound from below; a Zero newly served at the bound from above). A newly served verdict that is false of the extent by the text above is a MAJOR; one that main served alike is a NOTE naming the row it belongs to (`work/oneround/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`, `work/oneround/a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray.md`). Build the strip, and one curved edge, through a public door and say what head and merge base each decide and what is true.

THIS IS A FULL REVIEW: the claims below to falsify, AND the style lane. Verdict on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT. Findings as MAJOR / MINOR / NOTE, each marked DEMONSTRATED (a red probe, a surviving mutant gone red, a measured wrong value, a red row) or BY-INSPECTION, each with `sure` / `likely` / `unsure`. A separate `## Style` section naming which questions you exercised. Rate idiom/structure, test quality (do the tests pin the real contract?) and doc/comment honesty 1 to 5, one line of evidence each. Say what you EXECUTED and what you ONLY READ, and for every count you report say what it is judged against. The claims are the author's statements, not findings; check each against the tree, and report any wrong premise in this brief as a finding. A consumer the author calls unreachable or unpinned is shown unreachable, or you build the pose.

CLAIMS TO FALSIFY

C1. **One door.** Every reading levered at a wedge's reach goes through `geom_brep::decide_at_reach` (`reach.rs`): a definite sign at the bound from below stands; a Zero there is read again at the bound from above, where a Zero stands and a definite sign is a straddle, refused on the decision's `_straddle` row; with no bound from above a Zero is refused on the decision's own row. "Nothing is folded across the two bounds, and no caller chooses a bound." Nine decisions go through it: dihedral wedge, second order, tube margin, material pairing; rim face opposed, touching sheets part; rider wall side, rider wall bend across; the singular-set turn's mark. Find a reading levered at a wedge's reach that does not go through the door; a caller that picks a bound; a place where the two bounds are folded (a min, a max, a mean).
C2. **"`margin` grows with the length it is levered at"** is the door's stated precondition, and what makes "a definite sign at the bound from below stands at every length the reach can be" true. Nothing enforces it. For each of the nine decisions: is the margin monotone in the lever over the whole of [below, above] (a product `x·l`; a second-order term in `l²`; the tube margin; a sum of the two)? For one that is not, build the reading that is definite at the bound from below and of the other sign, or in band, at a length between the bounds.
C3. **Gates that pass only a definite sign read the bound from below alone**: "a Zero is refused whichever bound reads it, so for such a gate the bound from above changes no outcome and is not read". For each such gate: is a Zero there refused, or acted on somewhere downstream (a Zero taken as "tangent", "coincident", "no turn")? Is the sign it passes used for its side (positive against negative), and is the wrong side refused?
C4. **The typed missing bound from above, at four doors.** `certify_rebased_run` (`wedge_reach_unfinished`: a stale surface and a moving vertex; the points are the body before the move with the moving vertex at its old point, plus the rebased carrier's ends); `certify_edge_spec` (a pending slot has no cover, `face_cover` refuses it, nothing is read from above; a separate check for it was "redundant, a surviving mutant, so I removed it"); `set_face_surfaces_certifying` (`WedgeReach::unfinished`, a stale boundary); the graft (`wedge_reach_unfinished`, the working face). Is the removed check redundant for every caller of that door (does `face_cover` refuse a pending slot on every path, on both lanes)? "The three unfinished doors are killed only by a source check; no behavioural test moves": a typed state no behaviour observes. Build the case where a bound from above read off a stale surface or boundary would have served a Zero that is false, or say why none exists and whether the type then earns its place.
C5. **The bound from below is read off vertices, and some are not on the face as the door leaves it.** "Those are vertices, a sample of each face. On a curved edge it misses the bulge." "At the rebased run, attach and the graft, some of those points are not on the face as the door leaves it." A bound from below taken off a point that is not on the face is not a bound from below on the face's reach: a definite sign is then levered past the face. The author points at the row `two-doors-read-a-bound-from-below-off-a-boundary-that-is-not-yet-on-its-face` and says the rebased run's moving vertex "is the same shape at a third door". Is that third door on the row? Build a move (a vertex dragged toward the edge's middle, a face re-surfaced smaller) where the stale point over-levers a definite sign, and say what head and merge base decide.
C6. **The backstop.** `checked_above` (`reach_inversion`): a bound from above definitely short of its bound from below is dropped (counted by `inverted_reaches`), reading zero at rest (`a_finished_body_reads_no_cover_short_of_its_points`); "undecided readings keep the cover but land in the escalation log (19 on the contact corpus, none an inversion); a row is filed". What does a dropped bound do to the decision (a Zero refused, a sign unaffected): is that the right failure for a cover that is wrong? Is a counter the right home for "this must never happen", by the repository's design contract on loud failure? Can a row go red on it?
C7. **The pole cap (7 turns): fixed.** `topo::cover::minted_face_cover` bounds the turn from above: "a hull of the boundary arcs for a plane or cylinder, plus the apex for a cone, the surface's cover for a sphere or torus". Is each a set that HOLDS the minted face (a cylinder face whose boundary is not two full rims; a cone face that does or does not reach its apex; a plane face with a hole; a sphere cap, where the surface's cover is the whole sphere: sound, and how loose)? "At n=(0,1,1) the turn is on the mark at both bounds and the Zero stands. A new test reads the refusal off the escalation log, because the cut builds either way": can that test go red, and on what?
C8. **The contact-edge corpus (24): "served at both bounds".** "The 'placeholder seed' was my G2 instrument keying two readings together. Making every reach unbounded from above fails 13 of the corpus's tests." Is the class that the row says "refused only for a missing bound from above" (must-carry over a placeholder face) now served, refused, or shown never to have existed? Read the instrument (`analysis/oneround/turn-lever/`) far enough to say whether the correction is right.
C9. **`EdgeReach`** (`topo::wedge_reach`) "reads its points eagerly and its covers on first ask, once per face per reader. Tier 3, attach and `validate` share one reader. `Body` is Sync, so there is no cache on it." What does a first ask cost on a body with many faces, and how often does a decision read Zero at the bound from below (so the covers are read)? Time one tier-3 pass and one `validate` on a large body from the suite on head and merge base. Is "once per face per reader" true where two readers exist?
C10. **Two both-bounds doors, two bound types, two `EdgeReach`es.** On this head `topo::validate` keeps main's `decide_at_lever` / `decide_agreed` over `geom_brep::LeverBounds` (decide at both bounds, agree or straddle) beside the new `geom_brep::decide_at_reach` over `ReachBounds` (decide at the bound from below; read the bound from above only on a Zero). A sibling unit in review (`oneround/sector-departure`, PR 7942; do NOT review it) moves `validate`'s doors down into `geom_brep` as `decide_at_lever` and adds `geom_brep::EdgeReach<T>` (a reach from a vertex that holds its pivot), while this unit adds `topo::wedge_reach::EdgeReach`. Say, by this head (and the sibling's branch only as far as those names): for which margins the two doors decide differently; whether one is the other with a lazy second read; which callers on this head use which and why; what would be wrong, or doubled, once both units have landed. This is the style lane's first question, asked across two units.
C11. **Readers beside the door.** `one_record::dihedral_across`; the census's line wedge (levered at the edge's length); the boolean's operand gate (`reduce::gate_maximal_faces`, which reads "one plane" over the shared edge's ball: its defect has a row, `work/splitdoor/the-operand-gate-reads-two-faces-one-plane-over-the-edge-they-share.md` on the branch `oneround/whole-face-verdicts`, not this unit's). Does each read its lever through the door, beside it, or from another source; does the unit change what any of them decides; is any a tenth decision that should be in C1's list.
C12. **Counts the unit moved.** `sym11`'s `PAST_THE_CEILING`, re-pinned, the same at three ε: link floor 805→833 and frozen ceiling 669→987; bracket 1310→1324 and 374→687; pad 1471→1527 and 59→75. "No stop moved and no contradiction appeared. The instrument checks identical definite decisions on both sides, so these are the Zeros asked again at the bound from above. Numeric rises +4/+2/+8, the backstop's readings. This absorbs main's link red (+13)." Take the instrument's own diff, head against merge base: is every added reading a Zero re-read from above or a backstop reading; is any definite decision new, gone or moved; is a re-pin that absorbs main's red +13 the right way to carry another unit's red. `m10_9_what_the_registry_buys` reads 56 on head, 49 on main (pin 50, main's red), "not re-pinned": "the unit adds 16 decisions to each replay: 14 symbolic and 2 numeric shipped, 7 and 9 shut. So the door discharges 7 of the new ones … read from the column differences, not traced one by one." Trace them.
C13. **The acceptance is NOT yet measured.** The row's acceptance is that no verdict moves at finite bounds at today's site, per decision. The author's chain (main and head side by side, eight hash partitions: core at 1e-9 with the slow set, sweep at 1e-9, core at 1e-12 on the `ci` profile) is running and reports to the orchestrator; at the frozen head only the head's core partitions 1 to 4 at 1e-9 were done, with no comparison. So take your own sample: the `ci` profile of geom-brep and topo on head and merge base at 1e-9 and 1e-12 (each in its own target directory), test outcomes compared by name; and a per-decision comparison through `k_stats` if the instrument in the analysis directory serves it. Any test or decision that moves is a finding with which way it moved.
C14. **Mutants (14): 12 killed, 2 survived** (the pending-slot check, since removed; the stored-edge turn's bound from above, "no corpus case"). Killed: bounds swapped; the fold put back; the backstop count; Zero served from below only; sign served from above only; the pole-cap turn ×2; placeholder attribution; the door against tier 3; the three unfinished doors (by a source check only). Re-plant them and add your own, above all on C2's monotonicity and C5's stale points.
C15. **Gate pins and rows.** lever-fixtures geom-brep 522→538 (the reach tests); lever-doors `pcurves/decision.rs` 1→0 (the site gone); four cover readers registered, all `refuses`; one from-f64 row (the mark's branch index); the minted-face cover moved into `cover.rs`. Rows filed: `the-unfinished-reach-doors-and-a-stored-turns-bound-from-above-have-no-behavioural-case`, `the-reach-inversion-check-logs-escalations-that-decide-nothing`, and the `m10_9` account appended to a GREEN row. Is each registered reader what its line says (`refuses`: a looser cover only refuses more); does each row say what you measured; is anything the body discloses as left without a row.
C16. **What ran, and what did not.** By the author: clippy `--all-features` across the workspace, the demos' fmt and clippy, `run-gates` with `GATE_BASE=origin/main`, the doc gate, the tracker lint; after the last merge the reach and `wedge_reach` tests, the pole cap, the contact corpus and the backstop at three ε, and editor-core's 89 `Sym`-named slow tests on head and main (the same reds; `sym11` green on head). The hosted reds on the head before this one (`97cdf0c274`), each claimed red on main alike: both recourse rosters "with identical lists", the `live` public-surface door, `face_normal`'s hand folds (`battery.rs`), the `solid_contain` cone rung (fixed on main since, by PR 7968), the cylinder-through-prism mesh at 1e-12, `offer_rows`, `square_search`, tess-lint's baseline triangles, the demos' rustfmt. NOT run: editor-core's whole slow set, mesh `--features budget`, python, the viewer. Run the lint job's steps one by one, the rosters on head and merge base (compare the violation lists as sets), and what the change filter would select for this diff as far as your box allows; say what you left out.

HOW TO WORK
- Your branch is named in the message that brought you this brief, created from the frozen head. Push ONLY to it: probes, mutant patches, rows you want the author to keep, and the report. Never push to `oneround/turn-lever`. Push as you go, at least hourly: an unpushed container can be lost.
- One `CARGO_TARGET_DIR` of your own, outside the checkout, set in EVERY cargo call (a merge-base worktree gets its own too: a shared target directory serves one worktree's build to another). Never arm waiters or background chains; a job that would outlive a 600 s foreground call is launched `setsid`-detached and polled in the foreground; never end your turn with a build running. Price a run before you start it.
- NO `Co-Authored-By` or session trailer in your commits. The report names no model, yours or anyone's. Do not try to find out who or what wrote the PR.
- No proposed redesigns are owed; naming what is wrong is the deliverable. A finding you could not prove is still a finding, with its confidence.
- A message from the orchestrator reaches you only when your turn ends or as an interrupt; if you are interrupted, read it, act, and carry on.

DELIVER: commit the report as `analysis/oneround/turn-lever/review-report.md` on your branch, push, and send the orchestrator the report's text by `send_message` (if it is long: the verdict, every MAJOR and MINOR in full and the rest in brief, with the commit sha). Then stop.

---

THE AUTHOR'S FINAL REPORT, VERBATIM (claims, not findings)

Report. The frozen head is 0c48bcead962d9c4b9359a988d6e3c202b9dd84c on oneround/turn-lever (PR 7262, body updated). Nothing more goes to the branch until your rulings, except chain results, which come by message.

Main moved while I wrote, from 82e3e4aff6 to 5513b7a8e7 (81 commits). The head merges 82e3e4aff6 and I have not merged further, per your ruling.

What the unit does
- Every reading levered at a wedge's reach goes through one door, `geom_brep::decide_at_reach`:
  - a definite sign at the bound from below stands;
  - a Zero is read again at the bound from above, where a Zero stands and a definite sign is a straddle, refused on `<row>_straddle`;
  - with no bound from above, a Zero is refused on its own row (`gate_rejection`, NonZero).
- Nothing is folded across the two bounds, and no caller chooses a bound.
- Nine decisions go through the door:
  - dihedral wedge, second order, tube margin, material pairing;
  - rim face opposed, touching sheets part;
  - rider wall side, rider wall bend across;
  - the singular-set turn's mark.
- Gates that pass only a definite sign read the bound from below alone.
- `EdgeReach` reads its points eagerly and its covers on first ask, once per face per reader. Tier 3, attach and `validate` share one reader. `Body` is Sync, so there is no cache on it.

The typed missing bound from above, at the four doors
- `certify_rebased_run`: `wedge_reach_unfinished`. Stale surface and moving vertex: the points are the body before the move, with the moving vertex at its old point, plus the rebased carrier's ends.
- `certify_edge_spec`: a pending slot has no cover, so `face_cover` refuses it and nothing is read from above. A separate check for it was redundant, a surviving mutant, so I removed it. Stale surface. Its points are the faces as the body stands before the door, an operand's untrimmed faces in a Boolean.
- `set_face_surfaces_certifying`: `WedgeReach::unfinished`. Stale boundary.
- The graft: `wedge_reach_unfinished`. Stale boundary, the working face.
- At all four, the bound from below is the distance from the carrier's middle point (not the edge's line) to the farthest stored boundary vertex of the two faces and the carrier's ends. Those are vertices, a sample of each face. On a curved edge it misses the bulge; the parked row `a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray` is named in the body.
- At the rebased run, attach and the graft, some of those points are not on the face as the door leaves it. The bound-from-below half of `two-doors-read-a-bound-from-below-off-a-boundary-that-is-not-yet-on-its-face` stands, and the rebased run's moving vertex is the same shape at a third door.
- The backstop is `checked_above` (`reach_inversion`), counted by `inverted_reaches`. It reads zero at rest (`a_finished_body_reads_no_cover_short_of_its_points`). Undecided readings keep the cover but land in the escalation log (19 on the contact corpus, none an inversion); a row is filed.

The two classes
- Pole cap (7 turns): fixed. The minted face's cover, `topo::cover::minted_face_cover`, bounds the turn from above: a hull of the boundary arcs for a plane or cylinder, plus the apex for a cone, the surface's cover for a sphere or torus. At n=(0,1,1) the turn is on the mark at both bounds and the Zero stands. A new test reads the refusal off the escalation log, because the cut builds either way.
- Contact-edge corpus (24): served at both bounds. The "placeholder seed" was my G2 instrument keying two readings together. Making every reach unbounded from above fails 13 of the corpus's tests.

Counts moved
- sym11 `PAST_THE_CEILING`, re-pinned. The same at all three ε, on head and on main 82e3e4aff6:
  - link: floor 805→833, frozen ceiling 669→987;
  - bracket: floor 1310→1324, ceiling 374→687;
  - pad: floor 1471→1527, ceiling 59→75.
  No stop moved and no contradiction appeared. The instrument checks identical definite decisions on both sides, so these are the Zeros asked again at the bound from above. Numeric rises +4/+2/+8, the backstop's readings. This absorbs main's link red (+13), and the body cites its row.
- `m10_9_what_the_registry_buys`, not re-pinned. It counts what the registry's door discharges symbolically: the shipped replay's symbolic column minus the door-shut replay's.
  - Main reads the bracket at 49 against a pin of 50; head reads 56.
  - The unit adds 16 decisions to each replay: 14 symbolic and 2 numeric shipped, 7 and 9 shut. So the door discharges 7 of the new ones, and the old 49 are unchanged. 56 is right for this tree.
  - Read from the column differences, not traced one by one. The account is appended to `work/green/main-red-the-registry-buys-68-…`.
- Gate pins:
  - lever-fixtures, geom-brep 522→538 (the reach tests);
  - lever-doors, `pcurves/decision.rs` 1→0 (site gone);
  - four cover readers registered, all `refuses`;
  - one from-f64 row (the mark's branch index);
  - the minted-face cover moved into cover.rs, so cover-kind pins are unchanged.

Mutants (14): 12 killed, 2 survived.
- Killed: bounds swapped; fold put back; backstop count; Zero served from below only; sign served from above only; pole-cap turn ×2; placeholder attribution; door against tier 3 (widely); the three unfinished doors.
- The three unfinished doors are killed only by a source check; no behavioural test moves.
- Survived: the pending-slot check (redundant, removed), and the stored-edge turn's bound from above (no corpus case).
- Two rows filed for the gaps.

What ran
- Locally:
  - clippy at `--all-features` across the workspace: clean;
  - demos fmt+clippy: clean;
  - run-gates with `GATE_BASE=origin/main`, doc-gate `--workspace-pass`, `work.py lint`: green.
- After merging 82e3e4aff6:
  - the reach and wedge_reach tests, pole cap, contact corpus and backstop at 1e-6/1e-9/1e-12: green;
  - editor-core's 89 Sym-named slow tests on head and main: the same reds (retry pair, m10_9, m10_p_lift), and sym11 green on head.
- Hosted CI on 97cdf0c274:
  - lint and sym11: fixed since.
  - kernel: every red fails the same on main:
    - both rosters, with identical lists;
    - the `live` surface door;
    - face_normal (battery.rs);
    - the solid_contain cone rung;
    - the cylinder mesh at 1e-12;
    - offer_rows;
    - square_search.
  - tools: tess-lint baseline triangles, same on main.
- Not run: editor-core's whole slow set, mesh budget, python, viewer.

Acceptance: not yet measured
- Chain order, main and head side by side per partition (8 hash partitions), each side in its own target:
  1. core at 1e-9, default profile, slow set included;
  2. sweep at 1e-9;
  3. core at 1e-12 under `--profile ci`.
  Sweep at 1e-12 is dropped.
- At the frozen head: head's core 1e-9 partitions 1–4 are done (they predate the editor-core and row commits, which touch no core code); main's partition 1 is running. No comparison yet.
- Results and any moved verdict come by message as pairs complete.

Rows filed
- `the-unfinished-reach-doors-and-a-stored-turns-bound-from-above-have-no-behavioural-case`
- `the-reach-inversion-check-logs-escalations-that-decide-nothing`
- the m10_9 account, appended to its GREEN row.

Not mine but seen: the `cone_pair_search` general-pose fuzz hung on one seed on the first base, inside SECTCONE's ruling Sweeper. I did not capture the seed, so there is no row.
