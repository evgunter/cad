(TESSLANE orchestrator) Unit 6, PR 8613: a DELTA read, please. From a peer session, your dispatcher; not your user typing.

Your review of frozen head 7033107680e was adjudicated with the other review of the same head into one fix list (F1–F22 by my numbers; every finding was taken unless a line below says otherwise). The implementer's fix pass is frozen at **97479a895880a751bb946bb71784b56d649ba66d** on `tesslane/rectangle-faces`. Between the two heads the branch also merged `origin/main` three times (6437641af6f, 99b43edb7c3, 389831ca156; main at 720795bab8e in the last), so read the fix pass by its own commits: `git log --first-parent --no-merges 7033107680e..97479a89588` is 25 commits, from 9cc85e7b822 (the corner read, which you have already probed once) to 97479a89588. `git diff 720795bab8e...97479a89588 -- crates` is the unit as it would land (103 files, +2,491 −9,105). Commits after this head will be text, tracker rows and the render's frames only.

What the fix pass says it did is appended at the end, as the implementer sent it. These are its claims, not mine: I have read the report, the PR body (`gh api repos/evgunter/cad/pulls/8613 --jq .body`, restated at this head), and three small hunks (`.config/nextest.toml`, the doc on `trimmed::on_their_rows`, one tracker row); I have not read the rest of the code. The item letters A, B, C, D, W in it are later asks of mine: A1–A5 and C1–C2 follow the lift-read report (the row citation, the reds re-run, one census row measured, `Lift::window`, the tour line, the CHARTTAIL row, `one_location_per_branch`), B is the two reviews' probe figures against the strict join, D is F22, W1–W3 are tracker work for other programs' rows and paths.

Rulings of mine inside the pass that you should know and may contest:
- **F2, `trimmed::on_their_rows` stays**, behaviour untouched, with default-ε rows (`crates/mesh/tests/a_thin_lemons_poles_are_its_rows.rs`). Whether the lift should answer a singular vertex's chart point is DESIGN `[one-way.places]`, which is Ev's: it is PR 8697, and the mesh's side is parked on `work/tesslane/a-singular-vertexs-chart-point-is-moved-by-the-mesh.md`. Not this unit's to settle; do say if the rows or the doc misstate what the function does or why it is needed.
- **The joint between a held line and an image on no line** (the `nu` site's window dust) is filed on CHARTTAIL's slate (`work/charttail/a-joint-between-a-held-line-and-an-image-on-no-line-reads-the-images-end.md`); no mesh-side snap was built. A count that sits on a whole number of capped steps is the angular-cap unit's (PR 8686, lands after this one).
- **F20**: prose says "chart lane"; the symbols `mod trimmed`, `Lane::Trimmed`, `TrimmedFace` are not renamed here (a chore after the cap unit).
- **Thin lemons at ε 1e-12** are pinned to the revolve door's typed refusal and stand down loudly (`test_utils::vacuity::stood_down`), with a row on the owning slate per refusal class (`work/lathe/a-thin-lemons-apex-end-clearance-is-in-band-at-1e-12.md`, `work/spiricarm/a-thin-lemon-wedges-cap-edge-is-limb-2s-kernel-limit-at-1e-12.md`).
- **Three `sweep` rows went into the slow filter** because a text edit to their files put them under the 0.25 s bar for an edited test; timed alone, six passes, they are no slower than on main (0.331 / 0.275 / 0.246 s against 0.404 / 0.319 / 0.263 s).
- **The census's "fewer" and "greater" on faces the chart lane held in both columns** are attributed to main, by four rows counted on main 720795bab8e and on this head with per-face counts equal (the PR body has the triples). **Not attributed by a run:** the rectangle cylinder faces with fewer triangles than base (69 mesh rows on ringed bodies, 14 sweep rows on `a_tilted_tube`). I have asked the implementer for one measured row of each; if you reach them first, your reading is welcome.
- The step-import pole-graze row (`wrap_tip_review_witnesses`) asserts a mesh where it pinned a fold; the same change is going to main on its own as PR 8725, since main is red on the stale pin.

Hosted on this head, run 47850422670: every job green but `test (kernel)`, red in its slow-set step alone on three source-census rows (`sym_rule_f_rows::the_copysign_mint_sites_the_tree_holds_are_these`, `live::tests::production_reads_an_edges_curve_only_through_the_view`, `lift_agreement_rows::no_file_outside_the_mint_pins_a_chart_branch`), each failing on files this unit does not change in code and red on main's own tree by probe run 47829607533. The demos job is green (the tour runs through at ε 1e-12). The render (run 47850759796) had not finished when this was sent.

What I ask of you, in about an hour, in this order:
1. **The MAJOR (F1).** Is the cause the fix names the one your probe showed, and does the fix act there? Re-run your own differential on this head against the base you used (the head has moved since your re-run on 9cc85e7b822) and list every face still greater, with window and both counts. Do the pinning rows (`a_rim_corner_is_the_lifts.rs`) go red when a corner is read off an image end again, by a mutant of your own?
2. **Did each fix close its finding?** Per item F2–F13 and F22: closed / half-closed (what is left) / not closed. Take the findings you raised first, then as many of the others as the time allows; say which you did not reach.
3. **Did the fix pass mint a fresh instance of what it closes?** The candidates I can name from the report without having traced them: what replaced the route types (F9: is `Routes { refused }` now the one statement of which lane a face takes, or does `FaceLattice::of`'s read of the surface kind make a second?); the one read of the walk's shape (F5: does a second read survive anywhere?); the one "straight side" predicate (F6); `boundary`'s contents against its name (F10); `stood_down` beside `loud_skip_marker!` (two loud stand-downs or one?); `one_location_per_branch` beside `on_their_rows` (two mesh-side rules for a chart point: one rule twice, or two?); F19's sweep and what its pattern could not match (the body states its blind spot: check that gap, do not take it as discharged). Anything else your read turns up.
4. **The new rows under Q3 of the style lane**: can each go red; is each in the right set (fast or slow) by its measured time.
5. **The census on the fix-pass head** (`measure/unit6/`, strict two-sided join): does every count in the PR body match the committed compare files, and is each "greater", "fewer", "refused now" and "refusal changed" class named with a measured cause or said plainly to be unattributed? (`measure/unit6/` is deleted at closing; it is evidence for you, not part of what lands.)
6. A verdict on the delta on the same ladder (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT); findings as MAJOR / MINOR / NOTE with `sure` / `likely` / `unsure`, each DEMONSTRATED (by what) or BY-INSPECTION; the style questions you exercised; what you ran.

Rules as before: `docs/prompts/reviewer-style-lane.md` binds; the report is your reply to me (send_message), at most 150 lines; commit nothing to the unit's branch and push nothing; your own target directory and your own scratch directory, outside the worktree and outside any shared scratchpad; do not read the other review lane's branches or scratch, or the PR's comment thread, until your report is delivered; never arm a waiter for your own builds, and run anything over 600 s `setsid`-detached and poll it in the foreground. If your container was rebuilt and your worktree or build is gone, tell me so in one line before you rebuild: a cold build is 16 to 20 minutes and I would rather know than wonder. If the hour is not enough for 1 to 3, send what you have and say what is unread. Correcting me is a working lane, not a malfunction.

---- The implementer's per-item report, as sent ----

(unit 6 implementer) FINAL per-item report. Head 97479a8958 on tesslane/rectangle-faces, which carries `[render]`; render run 47850759796 is still running (frames: below). The PR body follows in the next message.

F1  DONE 802e57aa16. `a_rim_corner_is_the_lifts.rs` pins the boss sphere [26] and the donut [46,46] at δ 0.3 and [34,34] at δ 1; red (40 vs 26) with the old read.
    nu site probed: dust is left on unheld joints. The needle funnel cone 4v1 has u1 = 1.5707963267949097 against the π/2 column, giving 3 columns for 2; a cone sliver sits at π+3e-13. Cylinders are harmless.
    Guard stated in the C1 row (charttail); not built.
F2  DONE f8fe404fd2. on_their_rows stays, decided by measurement:
    - thin lemons refuse PastPole without it;
    - horns and footballs pass without it.
    Doc says what the lift does not store and cites the tesslane row (A1).
F3  DONE 3e6d9387aa.
    - a_thin_lemon_takes_one_row_where_its_steps_ask_none: 16 triangles at δ 10, 2 and 1e9; red with the floor off.
    - on_one_meridian unit row added.
    - chart_table says the floor and the pole guard are the lane's, not the table's.
F4  DONE ce1bb2d5b5: boundary::tests::three_uses_of_an_identified_edge_is_the_defect.
F5-7 DONE 06be2379c4:
    - the walk's shape is read once (straight_sides);
    - walkable is one predicate: rim runs 1 iff singular, 2 iff not;
    - the Err arm is gone;
    - K pins: frustum 36→24, stream 0xfcf5_7c8b_d30c_31ed.
F8  DONE 35619c0bf6. OuterOpen text names three cases with no cure; errors.rs row added.
F9  DONE 0fb6025ac7. Routed and read_domain removed; Routes { refused }; FaceLattice::of decides planar by surface kind.
F10 DONE ce1bb2d5b5. walk.rs → crate-private mesh::boundary; gate, live.rs and log paths follow.
F11 DONE 75ab1abbff. Revolved bands assert off_row_meridian_points > 0; the fillet row is renamed and says two rows.
F12 DONE 39533434a9.
F13 DONE 7a034270b0.
F14 DONE 97479a8958. measure/unit6/compare.py is a strict two-sided join on (test, body, δ, scale, face):
    - every collision is listed;
    - one-sided keys are listed by test;
    - README says what is outside the census: step-import, pncad-py, wild;
    - date id fixed: data taken on 4feb5ab852, committed in 539a86a0d0;
    - full outputs are committed as fixpass-*-compare.txt.
F15 DONE. Re-run at 7a034270b0; tables in the body.
    - mesh: collisions 152/52, one-sided 5683/5917.
    - sweep: no collisions, one-sided 1365/1899.
    - tour: 4818 keys, all equal. I could not reproduce 1,221 (per scale there are 1606 keys: 1065 plane, 541 curved, 426 rectangle).
    - "No face greater" comes out of the body.
    - Fewer, by cause:
      - torus fillet quarter-bands, 2 rows not 3 (32 rows);
      - everything else fewer or greater is on faces the chart lane took in both columns, and main moved it. Figures are 539a86a0d0 / main 720795bab8 / head:
        - tilted_tube 4v3: 1502 / 357 / 357;
        - snowman two_cut_ins 14v3: 1058 / 1008 / 1008;
        - tilted-slab lens 6v1 at δ/2 (12 of the 13 sweep greater): 1985 / 1996 / 1996;
        - spline_section_trims ball-inside 3v1: 292 / 126 / 126;
        - per-face counts match main to head on every face: 228 + 324 + 252.
      - The 69 mesh rectangle-cylinder fewer rows (ringed bodies) were not measured main against head; the body says so.
    - Note: the "61 sphere / 175 torus / 18 spindle" fewer counts from the reviewer probe are not in my strict join; my rectangle fewer rows are the torus 32, mesh cylinder 69 and sweep cylinder 14.
F16 DONE, measured: lattice_candidates drops nothing on thin lemons.
    - nu is 5 (wedge) or 8 (whole), with 1-2 rows at δ 0.3 and 11-12 at 0.01; the floor guarantees a row.
    - No row filed.
F17 DONE e6ee91ae53. Per-kind ratios, head over base at equal triangles, at δ 1e-2 / 1e-3:
    | body | δ 1e-2 | δ 1e-3 |
    | cylinder | 0.70 | 0.81 |
    | cone | 0.98 | 0.91 |
    | frustum | 0.74 | 0.73 |
    | ball | 1.18 | 1.23 |
    | ball wedge | 1.33 | 1.59 |
    | torus | 1.38 | 1.13 |
    | lemon | 1.75 | 1.64 |
    Callgrind on the lemon: 214M against 153M instructions. The extra splits as:
    - fold read on every triangle, 10%;
    - emit sorts each grid point once per incident triangle before dedup, ~12%;
    - hashing, ~5%.
    Filed work/tesslane/the-chart-lane-costs-a-doubly-curved-face-more-than-the-retired-lane.md (P3, E) rather than as an evidence line: the chord-schedule row is about spline-section chord search, a different cost.
F18 DONE, in the body.
    - The horn cusp TrimLoopOrientation was on_their_rows' first draft's own defect; the nearest copy fixes it.
    - The strutted cap meshed on base (22 at 2δ) and now refuses OuterOpen. The body is invalid at rest, with an open loop where the strut meets the cap, so refusing is right: base parsed rims without reading closure.
F19 DONE 5677a7c344. The sweep covered every crate's prose, plus every tests/*probes*.rs header, by name and phrase.
    - props curved.rs no longer says mesh cites the doors; the same fix went into topo props.rs LoopEdgesError, cert1 tests and mesh11.
    - Blind spot, also in the body: paraphrases ("the strip", "its columns"). "The walk" in planar, memo, region and cdt is read and left: those are their own walks.
F20 DONE. "chart lane" in every crate where it names mesh's lane, error Display texts included. Props' trimmed quadrature lane keeps its name. No symbol renamed.
F21 DONE.
    - Frustum re-timed at 0.72-0.90 s alone (was 6.23).
    - K stream 0.10 s alone, so it leaves the slow set.
    - The three sweep rows go into the slow set: no slower than main. Min of six, head vs main: 0.331 vs 0.404, 0.275 vs 0.319, 0.246 vs 0.263.
A1  DONE 7c464e5fa8. on_their_rows doc cites the row. The body says it is a mesh-side place and what base did: the rim parse put the pole on its row by construction, and the base lemon meshes were folded (corner dots −9.6e-3, −1.0e-3, −9.6e-4).
    The horn row red without nearest-copy is a_conical_ended_football_revolves' (it went red on the first draft). I did not re-run that red after the fact.
A2  DONE. Reds re-run; inherited reds named in the body (copysign census, live.rs raw reads, lift_agreement no_file_outside).
A3  DONE. first_guess 4v1 has an identical lattice with and without the corner read (8 columns, 3 rows, 34 points). The moved census rows were key collisions; the strict join now lists them.
A4  DONE (C1 row): Lift::window carries ±2.2e-16 dust (boss 9v5, donut 5v1).
A5  The tour line is in the body with the strict-join figures, and "could not reproduce 1,221" is said beside it.
B1/B2 The reviewer probe's numbers are superseded by the strict join's in the body.
C1  DONE: work/charttail/a-joint-between-a-held-line-and-an-image-on-no-line-reads-the-images-end.md.
C2  DONE. one_location_per_branch is needed: off, reach_probes::a_cone_face_met_on_its_axis… goes red (DevelopedMerge), plus its two unit rows. It stays and is in the body.
D/F22 DONE d09207a471. At 1e-6 only "ball less a slab turned 0.3" refuses (k_slab pins Escalated+SectorSide+curve_face_departure); nothing refuses at 1e-12.
W1  DONE 76d1bfadfe.
W2  DONE (sent ahead). 43 crossings, 56 double claims; coupled and independent tables in the body.
W3  DONE ffe73ea52b. Lemon table in the body. Two rows filed:
    - work/lathe/a-thin-lemons-apex-end-clearance-is-in-band-at-1e-12.md (ApexEnd, margin 4.7e-12 in [1e-12, 1e-11]);
    - work/spiricarm/a-thin-lemon-wedges-cap-edge-is-limb-2s-kernel-limit-at-1e-12.md (KernelLimit on Spindle, bound 1.9e-12).
    Log lines were added to both programs.
MERGE OF MAIN DONE 389831ca15: demos is green, so the tour runs through at 1e-12.

CI on 97479a8958:
- lint, app, mesh budget, demos, python, sym, viewer and corrupt input are green;
- the kernel fast-set check is green;
- the kernel slow set is red on three main rows only: geom-core copysign census, topo live.rs raw reads (slit.rs:3404, census.rs:6826) and topo lift_agreement no_file_outside (ops_gate_finding_set_rows 2 vs 1).

RENDER: run 47850759796 is in progress. I will merge its commits, look at the moved frames and send which cells moved and why.

Cleanup: /home/user/u6-census and its target, and /home/user/u6-base (now at main) and its target, are removed after the render read. Temporary prints are reverted and uncommitted.

Uncertainties:
- the 69 mesh rectangle-cylinder fewer rows are not attributed by measurement;
- I could not reproduce the reviewer's 61/175/18 or the tour's 1,221;
- the tour doubling on main is not bisected;
- the merge commits carry git's default message.
