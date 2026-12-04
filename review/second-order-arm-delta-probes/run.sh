#!/usr/bin/env bash
# Delta review of PR 8142 at 143cc0d38: the probes, as run (dev profile, 4 cores).
# Mutants and traces are env-gated: REVD_MUT=<name>[,<name>] (injective.rs `revd`,
# rest_facts.rs), REVD_LOG=<file> for the trace lines (REVD-EXIT, REVD-DROP, REVD-NEVER).
set -u

# 1. Trace: where the composed exit fires, where a tie is dropped by the lever,
#    where an End read is Never (no run / no carrier). Fast set, topo + sweep.
REVD_MUT=trace REVD_LOG=trace-fast.log cargo nextest run --profile ci -p topo -p sweep --no-fail-fast
#    -> 7645 run, 7645 passed; trace-fast.log: 3 REVD-EXIT, all in
#       injective::presentation_rows::a_pair_holding_a_tied_vertex_refuses_second_order_naming_it;
#       0 REVD-DROP, 0 REVD-NEVER.
#    The census list (slow rows included), same trace: no line at all (run-census-trace.txt).
#    Its one red, a_closed_conic_in_the_partners_face::a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent
#    (tier 3 TiedVertexUnread HigherOrder at the boolean), is main's: see main-run.txt.

# 2. Guard rows (unit), each mutant alone:
for m in onside along opp parts slope vlever sideon stuck norun interim noexit; do
  REVD_MUT=$m cargo nextest run -p topo --lib --no-fail-fast \
    -E 'test(/injective::(tied_rows|second_order_rows|presentation_rows::a_pair_holding_a_tied_vertex)/)'
done
# onside  -> a_zero_side_off_the_carrier_is_not_read_at_second_order
# along   -> a_zero_along_another_edge_is_not_read_at_second_order
# opp     -> two_faces_on_one_side_of_the_plane_are_not_read_apart
# parts   -> an_opening_under_the_band_is_not_read_apart
# slope   -> a_side_leaving_off_the_ray_is_not_read_apart
# vlever  -> a_bend_under_the_band_at_the_ties_arm_is_not_read_apart   (arm x 1e6)
# sideon  -> a_piece_with_no_side_on_the_plane_is_not_read_apart
# stuck   -> an_end_splits_only_where_a_smaller_cell_may_read_it        (end_exit only)
# norun   -> NOTHING (second_order_edge's extent None -> Undecided)
# interim -> a_pair_holding_a_tied_vertex_refuses_second_order_naming_it
# noexit  -> a_pair_holding_a_tied_vertex_refuses_second_order_naming_it

# 3. The pin mutant (8153's placement) on the witnesses: all four red.
REVD_MUT=interim cargo nextest run -p sweep --no-fail-fast -E 'binary_id(sweep::all) & test(/^(wedge_end_doors::(a_box_over_the_cusp_line_answers_every_op|a_plane_tangent_to_a_hole_answers_every_op)|self_intersection_proves_injectivity::a_declared_wedge_0_kiss_holds_by_the_second_order_arm|a_tied_vertex_is_kept_as_a_fact::a_solid_holding_a_tied_vertex_is_read_at_second_order)$/)'

# 4. Mirror mutants in Tier3Facts::moved (mirror-mutants.txt):
#    nodirneg (parting_dir mapped, not negated, under a reflection),
#    noswap (edges not swapped), both. Rows: the PR's moved-tie row, the review
#    probe row (wedge_end_doors::review_probe_every_moved_tie_field_matches_a_fresh_read),
#    the tangent-hole witness, the re-pinned tied-vertex row.
