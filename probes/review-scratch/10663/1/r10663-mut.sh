T=/home/user/ra10663/target/debug/deps/topo-146459e56e61c168
cd /home/user/ra10663/crates/topo
for m in "" off noends nearends curved skip again first; do
 R10663=$m $T --test-threads 1 --exact injective::presentation_rows::filled_corner_rows::a_filled_corner_is_parted_at_every_turn_and_an_overlap_at_none injective::presentation_rows::filled_corner_rows::a_filled_corner_is_read_on_planes_with_every_piece_on_one_shared_edge record_ties::a_union_filling_a_notchs_corner_in_its_faces_plane_finishes record_ties::a_corner_filled_in_the_faces_plane_is_shared_along_both_its_edges_and_only_there > /home/user/ra10663/r10663-mut-$m.log 2>&1
 echo "== $m"; grep "^test inj\|^test rec\|panicked" -A1 /home/user/ra10663/r10663-mut-$m.log | grep -v "^--" | cut -c1-220
done
echo ALLDONE
