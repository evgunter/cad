# PR 9580 (the admission floor): fix pass 1

Both reviews of the frozen head `1050bbf5ad922e4410f1fdb8223999117832112e` are in; both read NOT-MERGEABLE-AS-IS. Read both reports whole before you start:
- `review/PR-9580/report.md` on `oneround/review-admission-floor-a872c582` (@ `edcd82b1371f1afe20a339127a56e679b1e29d4f`), called "report 1" below;
- `review/PR-9580/report.md` on `oneround/review-admission-floor-7ccd20cb` (@ `2c580e77c1`), called "report 2".

Their probes and rows are written to be lifted. This is the adjudicated union. Do every item marked TAKE. DISCLOSE goes into BODY.md and the PR body. FILE becomes an issue (`python3 scripts/work.py new … --kind issue --program oneround`) with its `file:line` citations.

**HELD, do not touch yet.** Three findings go back to the reach-lengths designers, and possibly to Ev, before anything is built for them:
- the door's criterion for a reading between two admitted carriers (report 1 MAJOR 4, report 2 MAJOR 2), and with it what the family test draws over;
- the refusal's "or loosen the tolerance" text against DESIGN `[tolerance.recourse]` (report 2 MAJOR 3);
- the N1 count's statement and the order of the door against the cone unit (report 2 MAJOR 4, report 1 NOTE 1).
Leave the door's decision, its recourse text and the PR body's top as they are. You may add the reviewers' admitted-domain draws (report 1's `within_the_reach`, report 2's `at_the_reach`) as **printing** rows only, so the numbers are on the record; do not hold them to the budget. I will send the ruling on these as a second pass.

## Blocking

1. **TAKE: rows keyed to 1e-12 left behind** (report 1 MAJOR 1; report 2 NOTE 15). Three are red at the least ε: geom-brep `ladder_rows::the_ladders_in_box_slice_reads_every_pose_rightly`, sweep `near_tangent_census_edge_face_lane`, sweep `shell_general_door::a_curved_spline_cap_moves_with_its_sides_where_its_certificates_hold`. Fix those, and every read-only member report 1 lists: `encl_curved_loft_shell.rs`'s stale pinned text, `profile/tests/common/mod.rs`'s `LEAST_ROW_EPS = 1e-12` handed to a child (a refused ε falls back silently to the default, the pncad-py defect this PR fixed), `demos/tour/tests/tolerance.rs`'s `PINNED`, the two `(1e-12, width)` pad guards, `wire_loft_end_profile_lift.rs`'s `assert!(eps > 1e-12)`, `germ_sphere_torus_placements.rs`'s `eps == 1e-12`, `nightly.yml`'s summary regex, and `step-import/tests/tier_gate.rs`'s `eps_in` rows.
   - **Then sweep for the class by shape, not by spelling**: a float table keyed by ε, a format string that prints ε into pinned text, an ε handed to a child through the environment, an equality or ordering against a literal ε. Report the grep patterns you used and what each found.
   - Run every row you touch, and the slow rows of every file you edit, at the least ε, at 1e-9 and at 1e-6. Name the runs in the body.
2. **TAKE: the family rows call the sites' own formulas** (report 1 MAJOR 2, report 2 MAJOR 1). geom-core cannot see geom-brep, profile or topo, so a copy in `admission_families.rs` holds nothing. The final state: each family's row calls the site's own generic function, at `f64` and at `Interval`, so a change at the site moves the row. Where a site's formula is not a callable generic function, make it one at the site and have the site call it. Where it lives is yours (a test module beside each site, or a test crate that sees them all); one shared harness for the draws and the budget is better than eight. Then:
   - re-plant report 1's `sphere_gap` mutant and report 2's two site mutants, and show each red;
   - `plane_incidence` and `segment_circle` read different quantities than their sites (report 2 MAJOR 1's last two bullets): read what the site reads, and give the lengths that site does carry (`rise`, `clearance`, `terms`) a row;
   - the composed-frames row's read-back (report 1 MINOR 1, 33.11 u·D at effort 200): keep it printing, and DISCLOSE in BODY.md that it reads past 32 and why it is outside the rule (two chains), with the frames' own term of 91–99 u·D. If the README has no sentence that puts a two-chain reading outside the rule, say so in BODY.md as an open point; do not add README text for it in this pass.
   - the eleventh site (`Window::along_b`'s skew term, report 1 NOTE 4): a row, or FILE.
3. **TAKE: pin the reach door.** Kill every survivor in report 1's table and report 2 MAJOR 5, except S2 (equivalent), by rows that do not depend on where the reach's decision is drawn:
   - **O2**: a row reaching `certify` check 0 with an edge carrier past the reach (report 1's probe D shows the door is live);
   - **D2 and D3**: the boundary read at the reach itself and just inside, at `1 ± a few ulps`, not at ½ and 2; report 2's ×1.4 and ×1.5 must go red;
   - **O1 and T3**: a carrier past the box and past the reach at once; the box's refusal is named. Note the coder found T3 red under a topo row outside report 1's filter (`review_m4_pr2_transform::an_extreme_scale_image_is_the_session_boxs_to_refuse`); check, and pin it in the reach rows anyway;
   - **S1, S3, S4**: a spindle's minor radius, a spiric's offset named as `Offset` (drop the `|| g == Radius` arm), an ellipse's second semi-axis;
   - **E3**: `eps_admitting_length`'s value read, not only its prefix (this function may go, see HELD; pin it only if it stays);
   - **T2 at the default ε**, and report 2's motion mutant (the stored surface asked, not its image): a row that moves a body so a stored point crosses the reach.
   - Report each mutant red, at the default and the least ε.
4. **TAKE: a moved body's edge carriers** (report 2 MINOR 6, report 1 NOTE 2). `faces_past_reach` asks faces only and a move carries certificates. Ask the edges' carriers where the motion places them, and at the validate gate. A row: report 2's 3 km circle on an in-box arc, moved so its centre crosses the least ε's reach.

## Behaviour and claims

5. **TAKE: what the door admits without asking** (report 2 MINOR 8, report 1 style Q7). A non-finite stored length: trace "the datum checks refuse it by name"; if no check refuses it, refuse it at the door, named. At `Interval`, a length whose enclosure straddles the reach: say what the door does and make it refuse, not admit.
6. **DISCLOSE AND FILE: the band the door reads its reach from** (report 1 MINOR 2, report 2 MINOR 7). BODY.md discloses the choice; it does not disclose that a caller's band sets what is admitted (the d2 rows admit a line origin to 2.5e6 m at the least ε). FILE the follow-up to read the run's `Tol`.
7. **TAKE OR FILE: `Surface::Approx` and splines** (report 2 MINOR 9, report 1 NOTE 3). Splines: the box is asked over the span, and a control point outside the span enters every evaluation. Either ask a spline's control net against the reach, or build report 1's case and show the claim holds; else FILE it and correct the module doc. List the `ApproxSurface`'s description's lengths, or say why not.
8. **TAKE: the kink row** (report 2 MINOR 10, report 1 MINOR 5). Match the filed defect's text whole enough that the reach refusal's "description does not certify: the edge cannot be read" cannot pass as it. Correct BODY.md §4 and "What newly refuses" against the tree (the row is pinned and green, and at the least ε says nothing about the door).
9. **CHECK AND DISCLOSE: refusals outside N1–N3.** Build main (a worktree at the merge base) and run on base and head: report 1's arc at half the reach (`AnalyticRung3(KernelLimit{Cylinder})`, 1,267 km at 1e-9, 1,735 m at the least ε); report 2 MINOR 11's frusta at the least ε ("kernel defect"); report 2 MAJOR 4's frustum table at the default ε; the Earth-radius arc. Report which are new. Send me this table **as soon as you have it**, by message, before the rest of the pass is done: the held question needs it.

## Docs

10. **TAKE:**
    - BODY.md's "6.9×": the reach halved (5.07e6 to 2.53e6 m at 1e-9); the floor grew 6.93× (both reports). Name every pre-existing reader of the reach that now refuses at half main's lever (report 2 NOTE 13: the least turn, `mate/value.rs`, `replace_face.rs`'s spline foot), and say what you measured.
    - the two doc comments that say the reach is asked before the box (report 1 MINOR 3).
    - `arc_held_rows`' 61 duplicate entries (report 1 MINOR 7): remove them, and correct BODY.md.
    - the README's list of stored lengths (report 1 MINOR 8): name a plane's and a line's origin, an ellipse's semi-axes, a spiric's stand-off and an arc-held ellipse's anchor, or state it as a criterion that covers them.
    - `rigid_motion.rs`'s "by at most 16u·D, half the floor" (report 1 NOTE 5): true of one motion about the box's centre only; say what it covers.
11. **DISCLOSE: every stand-down and loosened pin at the least ε** (report 1 MINOR 6, report 2 NOTE 14), by site, in BODY.md. For each, say whether it is right and why. `analytic_image_rows.rs:1051`'s lever half reading nothing at any admitted ε, `chords.rs`'s bare `return` with no `vacuity::stood_down`, and `asm4_split_inline.rs`'s `0.5` → `2.0` at every ε each need a reason or a revert. `the_offer_stands_down` on rows that are not offer rows: their other assertions must stand at the least ε.
12. **Style**: take the style items of both reports that are cheap and inside the diff; list those you leave, with a reason.

## Then

- Local runs: geom-core, geom-brep and topo `--profile ci` at three ε; sweep's reach rows and every slow row of every edited file at three ε; clippy `--all-targets --all-features`, fmt, run-gates, the doc gate, `python3 scripts/work.py lint`.
- Item 9's table first, by message. Then ONE push, a "Fix pass 1" section in BODY.md and the PR body (leave the body's top as it is), and send me the head. Both reviewers will delta-read it after the held pass.
- The foreground rule stands: never arm waiters or background chains for your own builds or tests; launch anything that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground.
