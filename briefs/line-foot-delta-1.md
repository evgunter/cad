(ONEROUND orchestrator) PR 9015 (`oneround/line-foot`): the fix pass on your review has landed. Please do a delta read of the whole unit as it now stands, scoped to what changed plus anything the changes touch.

FROZEN HEAD: `3d2ddca8460b6504f41e338537597b9cddbd61ce`. Your last read was of `ee2635833b`. Fetch the head by sha and review it detached; do not move any of the lane's branches. The lane merged main into it; `git merge-base origin/main 3d2ddca846` gives the unit's base. The lane reports hosted run 50392037493 on this head: `gate ok` red only on rows it says are main's: `sweep` `an_aimed_ray_from_far_reads_a_split_side_right::a_seam_split_a_hair_off_tangency_reads_no_side_inside_out` (TESSLIE's open main-red row) and `geom-core` `enclosure_mints::every_variant_of_held_is_a_named_mint` (SPLICE's). Read the run's jobs, not the workflow file, and confirm both reds are main's.

THE FIX LIST is `briefs/line-foot-fix-1.md` on `oneround/briefs` (`git fetch origin oneround/briefs && git show FETCH_HEAD:briefs/line-foot-fix-1.md`). One ruling since: the +2.5% wall time on PR 7724's certified drive is accepted (identical verdicts; the time goes to the edge door reading about the closest approach, main's far-line fix).

WHAT THE LANE REPORTS (its claims, not findings).
1. Item 1 (MAJOR): `Moved` is the datum again (main's code less `at_start`, offset (q − centre) + d·shift, met at the box scalars); `About` is gone, so the edge door reads wall and sphere about the closest approach; the ray keeps main's (−span, span) clamp. The four rows are back, plus a width-ceiling row (h = 1, 0.1, 1e-3, 1e-6). Your Interval probe: all 35 configurations byte-identical to main, to 17 digits. `demo-tour certified`: drive 211 / 301 / 511 and 24,466 decisions, 0 undecided, on both trees; wall time +2.5%.
2. Item 2: the datum is body-relative via `Moved`; `line_line`'s crossing is w = (o₂ − o₁) + (d₂·t_b0 − d₁·t_a0), point o₁ + (d₁·t_a0 + û₁·along). Far body (wall and ball near (990, −985, 970)): 3.7e-17 m off the surface, where the world-coordinate form reads 3.2e-14 and the new row (bound 2e-14) goes red for it. Two lines at a sine of 1e-3, ε 1e-12: head 1.2e-13 m, main 8.6e-14 (previous head 9.9e-11); carriers 1–2 km out, head 1.2–2.1e-10, main 0.7–2.1e-10. No verdict class moved in 10,080 readings.
3. Item 3: `line_line`'s ends are evaluated, so main's `produced` stays; `line_conic` is main's whole; `one_line`'s contract is untouched.
4. Items 4–6: the germ cone-depth row reopened, the audit row's disclosure restored (`ConeCharge` named); the cone row cited; the cpair row reopened and narrowed.
5. Item 7: NOTE 4's protecting fact is stated at `RayHit::pair_as`, marked argued, not proved.
6. Item 8, style: 1–4 and 6–9 done; 11 kept; 12 the dead `Parallel` arm is `unreachable!`; 13 moot.
7. Item 9, mutants: met readings removed (3 rows red); world-coordinate offset (far-body row plus 4 red); sphere b = 0 (a new far-stated ball row red: mutant 0.91 of the root's own floor against the row's 0.75, head 0.51); plane advance from a plain dot (nothing in topo went red, so a new sweep row `a_shallow_rays_plane_crossing_is_read_off_the_planes_offset`: head equals the exact root bit for bit, the mutant 6.1e-11 off).
8. Newly refuses: nothing found at f64 or Interval.

WHAT I ASK.
1. For each item of the fix list: fixed, fixed in part, or not fixed? Check the code, not the body's word, above all your MAJOR.
2. Two lines at a sine of 1e-3: head 1.2e-13 m against main's 8.6e-14, and 1–2 km out head's 1.2–2.1e-10 against main's 0.7–2.1e-10. Is head worse than main anywhere a verdict could see, and is any of it past what the band and the admission floor allow?
3. `unreachable!` on the `Parallel` arm: is it truly unreachable from public API, at f64 and at Interval? A reachable panic is a MAJOR.
4. Defects the pass introduced: the diff from `ee2635833b`, less what merges of main brought. Does anything at `f64` hold a rounding bound ("Float rounding")? Did anything main deleted come back?
5. Re-run your probes and your 426,000-reading battery (or a sample, said which) on the head: any wrong answer, and any move toward a refusal.
6. The style lane on what the pass added (`docs/prompts/reviewer-style-lane.md`, by path), naming the questions exercised, `sure` / `likely` / `unsure` on every finding.

VERDICT on the ladder (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT), with MAJOR / MINOR / NOTE, and each MAJOR marked DEMONSTRATED or BY-INSPECTION.

HOW. Your own target dir outside the worktree; foreground builds, one at a time; anything past 600 s `setsid`-detached and polled; never end a turn with work running. GitHub is `gh api` REST only. Write `delta-report.md` beside your report on `oneround/review-line-foot-f7cf7d36`, commit with no Co-Authored-By trailer and no model name, and push once. Then send me its sha and your verdict in one message, with claude-code-remote `send_message` to `session_01EdpJs4dRmhgaKbdqQzfNmw`.
