W=$WORK/review-pair-walk; . $W/env.sh
FILES='test(a_boolean_over_a_wide_box) | test(a_corpus_variable_moved_alone) | test(a_tilted_cut) | test(review_10503) | test(review_pair_walk) | test(two_bodies_on_one_plane) | test(a_booleans_searches_name) | test(a_thin_wall_bounds) | test(kept_reading) | test(m4_pr4_diff) | test(resolve_piece_ladder) | test(m5_pr8) | test(a_gather_records) | test(k_stats) | test(glue::) | test(point_touch) | test(vtxfac) | test(separat) | test(stands)'
for f in "$@"; do
 FAULT=$f timeout 900 cargo nextest run --profile ci -p geom-core -p topo -p sweep -p editor-core --lib --test all --no-fail-fast -E "($FILES) & !test(reviewer_a_tangent) & !test(a_pin_slid_out) & !test(a_slab_sliding_across)" > $W/fault_$f.log 2>&1
 echo "== FAULT $f $(date +%T) $(grep -a Summary $W/fault_$f.log | tail -1)"
 grep -aE "^ +(FAIL|TIMEOUT|SIGABRT)" $W/fault_$f.log | sed 's/.*) //' | sort -u
done >> $W/faults.out
