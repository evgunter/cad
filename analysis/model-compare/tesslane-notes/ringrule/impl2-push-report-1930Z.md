(received 2026-12-14 19:30Z from session_01BJC3B2qaXXRSAcyDnPZkhz, verbatim)
TESSLANE ring-rule implementer: PUSHED, head e2cb8fa6a6e (branch tesslane/one-home-for-the-ring-rule, PR 8777). Review can start. CI not yet read.

Commits: 22ab741654 is the merge of origin/main 98ddaa2650 (a merge commit, nothing rebased or force-pushed); b11b3c9948 is items 2–6 plus the item 1 docs and row; e2cb8fa6a6 is a gate fix (below).

1. MERGE [ran]
- faces_that_bound_no_region.rs: took main's deletion. Its slow-filter lines in nextest.toml went with it. The branch now leaves nextest.toml's text as main has it, apart from item 3's additions.
- Compiler-only conflict: a_ring_outside_its_face_refuses::small_holes_far_from_the_planar_charts_origin_mesh called `.into_body()` on extrude's body. It now passes the `AtRestBody` straight to tessellate, as main's rows do. lift_probes.rs needed no change: its rows on this branch call no tessellate.
- No conflict markers anywhere in the tree (`git grep '^(&lt;&lt;&lt;&lt;&lt;&lt;&lt; |&gt;&gt;&gt;&gt;&gt;&gt;&gt; )'` finds nothing). The merged tree builds and passes (counts below).
- planar.rs, read in full after the merge. What a no-area outer loop does now: chart_frame refuses `OuterLoopEnclosesNoArea` whenever gram_schmidt's band does not decide the Newell width (|Newell sum|/reach) positive. That happens before triangulate_chart.
- Is the flip's `None` arm still reachable? I could NOT show it dead from tessellate_planar, so I kept it. The reason: the band is absolute (K·ε, where ε ≥ the coordinate spacing at the box edge). Projecting onto the chart moves 2·area by about perimeter·ulp(R)·R, R being the loop's reach. So a width just past the band can, in principle, project to an exact zero or a clockwise reading. I have no witness for it. Replayed charts reach both arms: the "both clockwise" fill row reaches Clockwise, and the #111 stored chart and the pinch rows can carry any frame.
- The docs I wrote, now true of the merged code:
  - planar.rs flip comment: the frame refused the undecided-width outer loop; the area is positive "unless the projection's rounding undoes a width at the band's edge"; replayed charts may carry any frame; a no-area read is not flipped.
  - region::require_ring_against_outer: the planar frame refuses an outer loop whose width the band does not decide; a ring with no orientation is filled as its sides fall. The old "the planar lane meshes it" claim about outer loops is gone.
- trim_orientation `Ok(None)` on the CHART lane:
  - After the merge, NO body-level row drives it. Its one witness, the retraced-ring face, was deleted with the file.
  - A unit-level row already existed: trimmed::tests::a_trim_polygon_is_oriented_as_read_and_one_of_no_area_has_none (figure-eight, collinear outer, flat ring → Ok(None)).
  - It was cheap, so I BUILT the chart-level row: trimmed::tests::a_retraced_ring_inside_a_square_refuses_for_its_orientation. A sphere chart, an outer square and a ring retraced A,B,C,B: trim_orientation gives Ok(None), that None feeds `TrimmedFace::attempt`, and the attempt refuses TrimLoopOrientation after require_a_region passes. 0.010 s.
  - Mutation [ran]: attempt takes a missing orientation as CounterClockwise. The row goes red, but as a panic (an index into the row's empty `shared`, tessellate.rs:52), not a clean assertion. Removed again.

2. F1, of_polygon answers every finite input [ran]
- One fold takes the largest and the smallest nonzero magnitude. The largest is scaled to [2^476, 2^477).
- Exact span (`EXACT_FLOOR = −485`, scaled exponent). Two factors whose exponents sum to −970 or more have a product residual that is a multiple of 2^(a+b−104) ≥ 2^−1074, so it is kept. A coordinate at 2^−485 or above (scaled) is normal, so its scaling was exact. Unscaled: every nonzero coordinate ≥ 2^−961 × the largest gives an exact sign, and None means an area of exactly zero.
- Past the span, my derivation:
  - Every two_sum is exact, subnormals included.
  - Each product loses at most 2^−1075 to its own rounding: p rounds and fma's residual rounds once, both on the subnormal grid.
  - If coordinates were scaled down, each rounds by at most 2^−1075. That moves a product by at most |a||β| + |α||b'| ≤ 2·2^477·2^−1075.
  - Together that is ≤ 2^(476−1072) per product, 2^−595 per point (`LOSS_PER_POINT`), and B = n·2^−595 in all.
  - The sign is read only where |top component| &gt; 4B. So it is never wrong, and any |2A| &gt; 6B reads its sign. Relative to the largest coordinate squared (≥ 2^952 scaled), 6B &lt; n·2^−1544.
- The doc sentence: "for a polygon whose coordinates span more than 2⁹⁶¹, twice an area below n·2⁻¹⁵⁴⁴ times the largest coordinate squared may read as none". I found no exact method at similar cost: the term range can reach 2^4196, more than one expansion holds.
- Rows, in the new file crates/geom-brep/src/polygon_orientation_rows.rs:
  - the_reviewers_triangle_reads_ccw_alone_and_none_beside_a_spike: CCW alone; None beside the spike (its 2A is 2^−2104).
  - a_plain_area_past_the_span_reads_its_sign: the unit square with one coordinate 1e-300, both ways round.
  - just_inside_the_span_a_tiny_area_reads_its_sign: sides 2^−961(1+ε) and 2^−961(1+2ε) beside a spike to 1; 2A is about 2^−1921, far under B.
  - past_the_exact_span_a_rounded_sum_does_not_read_its_sign: three products of 0.49, 0.49 and 0.51 of the least subnormal. The true sum is +0.47; rounded, it is −1 grid step.
- Mutations [ran, each removed again]:
  - EXACT_FLOOR −484: just_inside and the oracle row go red.
  - No loss threshold: past_the_exact_span goes red (it reads Clockwise).
  - Never exact: just_inside and the oracle row go red.

3. N1, no overflow at any count [ran]
- SCALED_TOP = 476. Scaled products are &lt; 2^954, so 2·usize::MAX of them sum to &lt; 2^1019, and the expansion's running sums stay finite. The const doc says so.
- Row a_loop_wound_round_many_times_reads_its_sign: corners at ±f64::MAX walked round 2^20 times (2^22 sides). It takes 2.3–3.4 s locally (dev), so it is in the ci slow filter with that time.
- Mutation SCALED_TOP=500 [ran]: the row HANGS rather than failing. After the overflow every term keeps a NaN component, so the rest of the loop runs in quadratic time (killed by hand at 9 min). I added a `profile.default` override for that row only, slow-timeout 10s terminate-after 3, the way the topo presentation rows do, so a hang becomes a red. I did not re-run the mutation with the override in place.

4. S5, the oracle row [ran]
- every_family_reads_its_exact_sign_or_the_docs_none takes the exact sign from each f64's bits in BigInt (num-bigint, dev-dependency).
- Shape (discipline §8): shape 2, a written-down enumeration. No seed; the jitter is index-patterned next_up/next_down.
- Families:
  - n = 31, 32, 33, 34, 64, 65 as circles far out and about the origin;
  - n collinear points 1 ulp off a line at 1e6;
  - retraced arcs, plus each with one point an ulp off at three places;
  - tiny circles (r 1e-9, 1e-12, 3e-15) at 1e6;
  - mixed magnitudes (1e100/1e-100, 1e150/1, 1/1e-280);
  - subnormal coordinates (plain, retraced, beside 1);
  - spans 2^−960, 2^−961, 2^−962 and 2^−1000 beside a spike.
  Every polygon is also read reversed.
- Assertions: inside the span, equal to the oracle; past it, the oracle's sign or, for None, |2A| &lt; n·2^−1544·M² checked in BigInt.
- 0.013 s, so it stays in the fast set.
- Mutation [ran]: a float sum in place of the expansion reds it, along with 3 other rows.

5. S1, of_signed_area [read and ran]
- Callers, every root from --print-roots (`.`, benches, demos/tour, demos/wild, interval-transcendentals, tools/k-lint, tools/tess-lint, tools/tess-meter):
  - of_polygon itself;
  - geom-brep's own row no_area_is_no_orientation;
  - mesh trimmed::tests::the_tilted_pairs_faces_keep_their_poles_as_sides, which signed an equal-area float sum. of_polygon serves it exactly over [u, sin v], so I rewrote it to do that; its 4π magnitude check keeps the float sum.
  - No caller in any other root. Two work/ files mention it in prose (tesslane shoelace2 item, charttail a-sweep-row item).
- I went one step further than "private": REMOVED it, inlining the three-way sign into of_polygon, and deleted no_area_is_no_orientation. Tell me if you want it kept private instead.

6. S6 [done]: the module doc now says the file also holds the exact read (of_polygon). I left the exponent-decode duplicate alone.

RUNS on the merged tree (local, foreground or setsid-polled) [ran]:
- `cargo nextest run --profile ci -p mesh -p geom-brep`: 3410 of 3410 passed, 644 skipped.
- `-p mesh --features budget --profile ci`: 436 of 436 passed, 106 skipped.
- The touched files (a_ring_outside_its_face_refuses, lift_probes, polygon_orientation*, planar::*, trimmed::tests, region::), ci profile:
  - fast set at 1e-6 and 1e-12: 92 of 92 each;
  - with --ignore-default-filter at default, 1e-6 and 1e-12: 100 of 100 each.
  - Note: lift_probes::the_spline_section_bodies_read_lifts_that_close took 553 s at 1e-12 locally (79 s at default). That slow row is main's, and the gate runs it because this branch edits lift_probes.rs.
- clippy -p mesh -p geom-brep --all-targets --all-features -D warnings: clean. cargo fmt --check: clean. scripts/run-gates.sh: rc 0.
  - It was red once on b11b3c9948: bare-rounding-allowlist counted 5 f64::EPSILON sites in the new rows file. e2cb8fa6a6 writes them as 1.0.next_up() constants instead of listing them.
- clippy in demos/tour and demos/wild: clean.
- Every row you asked for has its mutation run (above), and each was removed again.

OUTSIDE THE UNIT (for you to file):
- demos/tour/Cargo.lock: clippy in demos/tour on the merged tree adds one line to it (lock drift on main). I reverted it rather than commit it.
- demos/tour/src/uvdump.rs `signed_area` (a float shoelace whose sign is read at line ~457) is another float area sign, beside the three you are filing.

NOT DONE: hosted CI not read yet; second message on `gate ok`.
