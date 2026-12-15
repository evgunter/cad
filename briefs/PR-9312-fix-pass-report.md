chord-lens-cut: the review's fixes are pushed. Head dc7151ffdb, FROZEN for the reviewer's delta (a65 commits since 2eaba27a07: 199b9c120d cull, 4a25ca9160 fixes, dc7151ffdb doc).

HOSTED on dc7151ffdb: gate ok = failure, from two reds, neither mine:
- slow set: 59/60. The one red is pncad-py prose_census (FootUnsettled), inherited. My three slow-filtered rows passed there.
- test (kernel): 14,939/14,940. The one red is sweep the_football_revolves::a_thin_lemons_lune_and_half_take_no_row at eps 1e-12: revolve refuses limb 2, before any mesh. Main carries it: work/green/main-red-a-thin-lemons-lune-refuses-limb-2-at-1e-12-on-60b1bd35595.md (and two siblings).
Every other job green: lint, test (app), python, demos (both), budget meter, tools, closure, corrupt input, viewer, sym, interval, step.
Main is 222 commits ahead of the branch; I have not merged it in.

PER ITEM
1. Done. The cull is a bvh::Bvh per face per round, queried by each chord's lens region.
 - (c) The bound, lens.rs lens_region: a found point is within sagitta + rounding of a carrier point on the arc, since condition (3) holds.
   - Circle arc ≤ half a turn (run-time check): every arc point is within the sagitta of the chord between the carrier's own end points. Region = that chord's box grown by 2·sag + 2·allowance.
   - Other carriers: Curve3::cover_over_at(span).aabb grown by sag + 2·allowance; no cover gives poison, i.e. everything is read.
 - (b) Count row lens::tests::the_lens_read_grows_with_the_holes_not_their_square: pairs read on 16 holes == 16 × on 1, at δ 1e9, exact; the old read gives 256×. I did not use 400 holes, measured: building the 400-hole plate alone takes 40 s in debug, while the pass takes ms. Removing the cull reds it.
 - (a) Table, release, best of 3, same triangle counts; base re-taken here. Columns base 671265c43b / frozen head 2eaba27a07 / new head 4a25ca9160 (the code is unchanged at dc7151ffdb):
   plate 100 holes δ1e9 0.0075 / 0.0608 / 0.0087; δ0.01 0.0146 / 0.1210 / 0.0167; δ0.001 0.0487 / 0.3900 / 0.0539
   plate 400 holes δ1e9 0.0387 / 0.8381 / 0.0330; δ0.01 0.0833 / 1.6611 / 0.0669; δ0.001 0.2550 / 5.4358 / 0.2370
   60-collar δ0.001 0.1015 / 0.0598 / 0.0505
   Debug, new head: 0.023, 0.050, 0.168, 0.090, 0.192, 0.653, 0.167 (base 0.014, 0.031, 0.095, 0.053, 0.117, 0.407, 0.089).
2. Each mutant now reds a row through the chord pass or tessellate, unless noted:
 - Foot vs middle: reds lens::tests::a_shallow_frustum_meshes_once_its_chords_are_cut_at_the_feet (the large rim holds a point square to each small-rim point in a lens) and forty_holes_in_one_lens_clear_in_four_rounds.
 - Pick farthest from the middle: reds forty_holes… (40 holes at r 0.998: [2, 4, 8, 12]; 24 at 0.995: [2, 4, 8]).
 - Identity skip: pinned. Dropping it reds 18 of 19 rows. The real reason is that a chord end's own foot, read back through the carrier, lands a rounding inside the arc, and the degenerate triangle reads as a tie. The doc now says that.
 - Bisection: gone (item 6).
 - Circle strictness: one sentence in lens.rs (no body places another point's foot bitwise at an end; unpinned).
 - Surface list: "read every surface" (sphere, torus, spindle added) stays green. One sentence at lens::reads: it is the rule's scope and no row holds it.
 - Old condition (3), the side test: REMOVED (no body needs it). The README and docs now give three conditions; the synthetic row is gone.
3. Done. the_lens_finds_no_point_on_faces_that_mesh_right reads the real pass (chords::chains + lens::cut), widened with a rod cut 60° to its axis and taken at five δ.
 - Dropping the sagitta condition in BOTH places, the read and the region, reds it (8 rows red).
 - Dropping it in the read alone stays green: the region already excludes those points. That in-read check is not pinned alone: the box is looser than the ball, but no body places a point in that gap.
 - The tee was dropped: its union takes 27 s to build in debug.
4. Done.
 - Rounds row: forty_holes_in_one_lens_clear_in_four_rounds (40 and 24 holes, closed, holes open).
 - a_ring_outside_its_face_refuses gains:
   - a_pocket_in_a_caps_rim_chords_lens_beside_a_sphere_meshes (probe I chord1 f0.5; refused at base);
   - a_pocket_in_a_caps_rim_chords_lens_beside_a_torus_meshes (probe O chord0 f0.3; meshes at base too; held watertight);
   - a_pocket_in_an_elliptic_rim_chords_lens_on_its_cap_meshes (probe G-cap chord0 f0.5; refused at base).
   All three get check_mesh and check_volume at five δ.
 - Sphere-face typed refusal: a_pocket_in_a_sphere_rim_chords_lens_refuses_until_delta_rounds_the_rim (it was already there).
5. Done. (3) is now |P − F| ≤ sagitta + rounding. Row: a_point_on_a_chord_stands_in_its_lens (the triangle hole, tip at cos 22.5° on 22.5°), 2 cuts, meshes at 1e9 and 0.1. A strict read without rounding reds it.
 - The tip on the chord at 10° (your probe M-tip-on-chord10 k2) still refuses UnresolvedWinding, at head and now alike: not taken.
6. Done. Circles go through Curve3::nearest (the same bits); other carriers through Curve3::foot_within(p, span, mid, band), with no foot where unsettled() is Some. The band comes from the new Routes::band(). No local foot-finder remains.
7. Done. One spelling, as_circle. The ellipse sagitta is one evaluation at the parametric middle (exact). My call: circle_sagitta(ρ, span) lives in sizing.rs beside sagitta_step, whose bound it is. Splines and spirics keep 31 samples, and the doc says which way that falls: it may miss a cut, and the face then meets the refusal.
8. Done. Cylinder and cone faces read AnalyticRow::folded, with singular corners from row.is_singular(p, band) (undecided reads as singular). Planes read validate::folded with no singular corner (no row).
9. Done. compute_chords mints from the chains' points: one evaluation per interior point.
10. Done. lens::reads is the code's one list. types.rs (both docs and the Display), trimmed.rs, chords.rs and the test header point at the rule or at lens::reads. The README's rule sentence keeps its own words and names lens::reads.
11. Done. cut(body, routes, chains, budget) answers Pass { cuts per round, read }. chords::chains is split out of compute_chords; rows call both directly. No cfg(test) remains in production. The budget is a parameter; no body reaches 16, so the budget row passes 0 and 3.
12. Done. Display: "the chord pass's lens read still finds a boundary point between a chord of its face and the chord's arc once its cut rounds are spent".
13. Done. The chords.rs module doc's last paragraph names the cuts and the one evaluation; ChordPass says "the parameters they were sampled at (the schedule's and the lens's cuts)".
14. Done. "Every point of the closed lens meets (3)". The sagitta's sampled direction is stated as above. The worked example and the end-rounding defence are gone.
15. Done. The README says what the_lens_finds_no_point… holds, in the present tense.
16. Done. FoldedTriangle keeps one parenthetical pointer to lens::reads. The trimmed.rs comment reads "(where the chord's-lens rule, crate::lens, has not cut it)".
17. Done. One loop; the refusal is decided where a round finds a point and the budget is spent; no unreachable!.

WHAT MOVED (measured)
- Your probe families b, c, g, i, m, o in release, frozen head against new head: 596 of 598 readings identical, triangle and position counts included. The 2 that moved are M-tip-on-chord k2 at 1e9 and 0.1: Triangulation → OK.
- Mesh digests on my probe set (frustum, ring, discs, perforated, collars; debug and release): identical between the frozen and new heads.
- Re-blessed: nothing.

RAN (local)
- cargo nextest run --profile ci -p mesh: 432/432 (at 4a25ca9160).
- cargo nextest run -p mesh with the slow set: 538 run, 536 pass; the 2 reds are the d9_mesh_goldens pair.
- sweep: --profile ci 3,051/3,051 earlier. The whole of sweep in RELEASE (debug takes hours): 4,465 run, 4,437 pass, 28 fail.
  - All 28 fail identically at base 671265c43b in release in this container. One of them is pinch_faces_tessellate::a_face_through_two_vertices_on_one_point_tessellates, a mesh refusal: it fails in debug too, and with the cut switched off. It is filed as container-dependent in work/green/platform-dependent-test-pins-from-std-transcendentals-in-fixtures.md.
- clippy -p mesh --all-targets --all-features -D warnings: clean. scripts/run-gates.sh: exit 0. check-slow-set-names (mesh listing): exit 0.
- Mutation table: above, 10 mutants.
- Slow filter gains, with timings in .config/nextest.toml: lens::tests::forty_holes… (1.26 s), lens::tests::the_lens_budget… (0.92 s), a_ring…::a_pocket_in_a_caps_rim_chords_lens_beside_a_torus_meshes (0.38 s).

NOT RUN: sweep's slow set in debug; mesh at the 1e-6/1e-12 rows locally; your probes d, e, f, h, j, l, n, p, q at the new head.
FILED: nothing.
The worktrees /home/user/chordlens-base and /home/user/chordlens-head are still on disk; I'll remove them on your word.
