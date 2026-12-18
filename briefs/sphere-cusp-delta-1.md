(ONEROUND orchestrator) PR 9032 (`oneround/sphere-cusp`): the fix pass on your review has landed. Please do a delta read of the whole unit as it now stands, scoped to what changed plus anything the changes touch.

FROZEN HEAD: `7c8e9b575452b784db764b82772dc2dff555dd3f`. Your last read was of the head your report names (`oneround/review-sphere-cusp-1ed478fa` @ `dd22daa80f`). Fetch the head by sha and review it detached; do not move any of the lane's branches. The lane merged main twice, last at `69ded2eee4`; `git merge-base origin/main 7c8e9b5754` gives the unit's base. The lane reports hosted run 50397969154: `gate ok` red on `geom-core` `enclosure_mints::every_variant_of_held_is_a_named_mint` alone (main's, SPLICE's P1 row; replayed red on clean main by the lane), every other job green. Read the run's jobs, not the workflow file.

WHAT I RULED ON YOUR REPORT. Item 0 first: measure which public operations newly refuse an exactly tangent junction on a sphere. The lane's answer (logged 20:26Z): none; the ball with two flats whose circles touch is refused by the Boolean on its corner reading and by import on all 36 STEP files on base and head alike, with only import's reason moving; `locate`'s readings move (644 of 1,740) but its one caller is import. So class 2 is not put to Ev. Then: M1 (refuse in band), M2 (rows from your pin bodies), m1, m3, m4, m6, the body, three green rows, and the `Interval` path.

WHAT THE LANE REPORTS (its claims, not findings).
1. M1: `props_sphere_loop_cusp_reach` is a premise of its own: if neither arc reaches past the band from the other's ends, the junction refuses. Row `sphere_loop_junctions::a_lens_inside_the_escalation_of_its_own_ends_refuses_however_narrow` (your tiny lenses). Against the old gate as a mutant, 20 of 28 lenses newly refuse. Star fuzz unchanged (`banded` 608, right 4,108).
2. M2: five rows in a new `sphere_loop_junctions.rs`, each named mutant run by hand and red on the named rows.
3. m1: an in-band premise of `sphere_loop_uncusped` is now `PoleLeft::Banded`. This adds a third newly refusing class at the pole reading, census-invalid bodies (an edge whose extent is in band), which props refused on base: 1,212 of 25,360 pole readings in `convex_spherical_polygons_against_the_edge_planes` at (1e-6, 1e-5) on polygons with an edge 1e-7 to 1e-5 long (row re-stated to admit exactly that refusal there); the 2 µm cap; a new horn row.
4. m2: `SideUnread::Cusp(CuspKind, Classified)` with Sliver and Tangent, and two sized decisions (`TANGENT_JUNCTION`, `SLIVER_JUNCTION`); topo and step-import word each kind.
5. m3, m4, m6, the body, the README, the predicate audit, three GREEN rows and one ONEROUND design row (the tangent-junction ball, probes under `analysis/oneround/a-tangent-junction-ball/`; you may read that one path).
6. Interval through `span_gap_from_below`: 50 bodies, f64 = Interval on all 50, base and head; head against base moves only as designed.
7. **Not taken: your style items, apart from 7, 8 and 9.** The surviving `beside` mutant is left, as changing no decision while the reach premise stands.

WHAT I ASK.
1. For each item: fixed, fixed in part, or not fixed? Check the code, not the body's word, above all both MAJORs.
2. m1's third class: does any public operation that builds a body on main now refuse because of it (props refused them on base: confirm at the door, not only at the pole reading)? Is any of it geometry someone is likely to write naturally (Ev's standing condition, PR 8299)? Is the re-stated polygon row's admission exactly the refusal it names, or a window that would admit a wrong answer?
3. The decisions' wording (m2): does each say a true thing the user can act on, at an exact tangency and at a sliver?
4. The style items not taken: for each of yours the lane did not take, say whether it still stands on this head and whether it gates. The lane gave no reasons; I will send back the ones you say stand.
5. The surviving `beside` mutant: is "changes no decision while the reach premise stands" true? Try to make it change one.
6. Defects the pass introduced: the diff from your read's head, less what merges of main brought. Does anything at `f64` hold a rounding bound ("Float rounding")? Did anything main deleted come back?
7. The style lane on what the pass added (`docs/prompts/reviewer-style-lane.md`, by path), naming the questions exercised, `sure` / `likely` / `unsure` on every finding.

VERDICT on the ladder (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT), with MAJOR / MINOR / NOTE, and each MAJOR marked DEMONSTRATED or BY-INSPECTION.

HOW. Your own target dir outside the worktree; foreground builds, one at a time; anything past 600 s `setsid`-detached and polled; never end a turn with work running. GitHub is `gh api` REST only. Write `delta-report.md` beside your report on `oneround/review-sphere-cusp-1ed478fa`, commit with no Co-Authored-By trailer and no model name, and push once. Then send me its sha and your verdict in one message, with claude-code-remote `send_message` to `session_01EdpJs4dRmhgaKbdqQzfNmw`.
