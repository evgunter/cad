export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/home/user/mp-target} CAD_TOLERANCE_EPS=1e-9
cd /home/user/cad
F='test(=lib_sel1_geoselect::the_geometric_selector_materializes_the_authored_die_composed_selection)|test(=emit_union_borders::a_slot_across_a_sunk_boss_divides_its_merged_wall_by_the_slot_walls)|test(=emit_boolean_vertex_keys::a_covered_pair_is_named_alike_in_both_orders)|test(=emit_shared_rim_several::a_member_inside_two_others_is_in_their_rims_set)'
rm -rf ${MP_OUT:-/tmp/mp-out}
RUST_MIN_STACK=268435456 MP_DIR=${MP_OUT:-/tmp/mp-out} MP_WIDTH=1e-6 MP_MEMBERS=-1,-0.5,-0.01,-0.001,0,0.001,0.01,0.5,1 cargo nextest run -p editor-core --test-threads 4 --no-fail-fast -E "$F"
echo EXIT $?
