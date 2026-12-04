PR 7573: a CONDITION FAILS on the merged tree, so I'm stopping as the integration brief says. Head is 0ac014e78f, pushed, with the pair trigger restored on the merge of main 080fefddfe.

CONDITION (c), the triangles the pair trigger adds against the merged tree with the trigger off (per-call digests, ε default, 5-min nextest cap alike on both sides):
- `mesh` whole: +0.01%, 0 outcome flips, 13 rows move.
- `sweep`'s meshing modules: **+4.96%**, 0 outcome flips, 6 rows move. Without `spheres_crossing_off_every_edge` it is **+0.026%**.
  - `spheres_crossing_off_every_edge`: +413,416 triangles (+15.6% of the module). The trigger fires as designed on thin lenses: a 0.01 or 0.001 ball centred on the unit sphere beside its pole (`a_circle_beside_a_pole_builds_though_the_mesher_refuses_it`, `a_trimmed_face_cut_beside_its_pole_builds`, `a_ball_near_tangency…`). Both lens faces are laid by main's trimmed sphere arm on the shared circle's chord points alone, thousands of them at δ 5e-3, and the trigger splits every inside side. 15,998→47,992 and 31,427→94,279 triangles a face; 1,598→4,792.
  - `bisector_nodes::slanted_bores_build_every_operation_one_difference_pinched_to_itself`: +1,224 (210→384 a face).
  - `snowman`: +248 (the caps).
- These are the faces that drove V2/V3's +7%. They are two faces within δ, the trigger's own class, but their patches are 10⁴ triangles, so they dominate a triangle-share condition. The fix list's earlier "+0.002% over sweep" was taken on the pre-merge tree, where that arm did not lay these lenses rim-only. The 12-02 head's sweep run died in the outage, so I have no same-day comparison on the first merge.
- The question for you: does condition (c) read +4.96% as failed, or as "fires only where two faces are within δ" (all 6 moved rows are such bodies; +0.026% on everything else)? I'm not changing anything until you rule.

EVERYTHING ELSE on this head:
1. Unit conditions (a)/(b) on the merged tree against origin/main:
   - The 636-cell class: 0 refused, 0 flat, 0 negative (480+21 cells, least 0.363 of main's; with the split off 16+12 flat and 13+12 negative).
   - The bored ball: 0 refused or non-positive where main is positive (main itself is non-positive on 10 cells).
   - The family: 3/20/26/138, 133 cells under half, least 0.014/0.018, the same as at the first merge.
2. Mutants (`mesh`, pair trigger):
   - Two corners swapped: 14 rows red.
   - Pieces on another face's row: red only after I added the bored ball at δ 0.02 to `every_lane_reads_the_pieces_of_its_split` (12120eacda). That gives `CertificateExceeded`, bound 0.046 against 0.02. The certificates are one-sided (r minus distance), so a wrong row reads past δ only where its radius is the larger.
3. The moved list against origin/main 080fefddfe (`mesh`, renamed rows paired):

   | row | triangles |
   |---|---|
   | cone sliver | +436 |
   | rod sliver | +560 (the review's figure; the PR's +3,676 was wrong) |
   | crossing rods | −632 over 4 calls (the row hits the cap, so partial; review −1,288) |
   | ball under its pole | +8 |
   | ringless cone near its apex | +36 (added) |
   | needle funnel | +664 |
   | quarter-turn funnel | −24 |
   | the walked bores | −436 and −88 |
   | `route_rows` split side | −172 |
   | k_stream | −8 |
   | lens | −8 |
   | collapsed lofts and d9 goldens | −30 to −242 a row |

   27 refusals of main's mesh here; none goes the other way. `sweep`'s list against origin/main is still running.
4. Pre-push on 0ac014e78f so far, all exit 0: fmt, benches fmt, work lint, gates, workspace clippy, doc gate, budget clippy. The rest is running.

Everything else in the delta-fix list is done and committed. The PR-body sections are drafted, waiting on (c) and the `sweep` moved list.
