source /home/user/probe5-scratch/env.sh
cd /home/user/cad
F='test(=lib_sel1_geoselect::the_geometric_selector_materializes_the_authored_die_composed_selection)|test(=emit_union_borders::a_slot_across_a_sunk_boss_divides_its_merged_wall_by_the_slot_walls)|test(=gap_reads_vertex_and_edge_cells::real_bodies::interval_lane_encloses_the_f64_gap)|test(=edit_bore_chamfer::a_holed_plate_chamfered_all_round_names_every_entity_once)|test(=edit_step_segments::a_reversed_via_closes_fillet_arc_reaches_its_wall)|test(=emit_boolean_vertex_keys::a_covered_pair_is_named_alike_in_both_orders)|test(=emit_crossing_sense::an_edge_crossing_of_two_members_is_named_alike_in_either_order)|test(=emit_shared_rim_several::a_member_inside_two_others_is_in_their_rims_set)'
M30_PROBE_DIR=/home/user/probe5-scratch/wide M30_WIDTH=1e-6 cargo nextest run -p editor-core --profile ci --test-threads 3 --no-fail-fast -E "$F"
echo EXIT $?
