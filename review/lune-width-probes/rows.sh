#!/bin/bash
# usage: rows.sh tag
cd /home/user/cad
export CARGO_TARGET_DIR=/tmp/claude-0/s/974871215260/scratchpad/rlw/target
S=/tmp/claude-0/s/974871215260/scratchpad/rlw
cargo nextest run --no-fail-fast -p topo --lib -p sweep --test all -E '(binary_id(topo) & test(tied_vertex::rows)) | (binary_id(sweep::all) & (test(a_lune_on_a_cap_reads_at_its_width::) | test(=bisector_nodes::a_single_cap_just_past_the_band_builds_as_the_parting_leaves_it) | test(=bool5r1_probes::probe_the_dimple_lune_through_revolve_across_the_slit_window) | test(=bool5r2_wedge_reach::a_hairline_revolve_of_a_dimpled_ring_refuses_typed_at_the_props_door) | test(=a_curved_keel_in_the_plane::a_curved_keels_lips_tie_at_higher_order_and_the_split_refuses)))' > $S/rows-$1.log 2>&1
echo DONE >> $S/rows-$1.log
