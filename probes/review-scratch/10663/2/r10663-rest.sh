cd /home/user/rb10663/crates/topo; B=/home/user/rb10663/r10663-bin; L=/home/user/rb10663
O=injective::presentation_rows::r10663_rows::r10663_oracle
or() { R10663=$2 R_MODE=$1 R_SEED=$3 R_N=$4 timeout 850 $B --exact $O --nocapture > $L/r10663-or-$1-$2.log 2>&1; }
while pgrep -f "r10663_oracle" >/dev/null; do sleep 3; done
(or 1 0 5 250000; or 0 5 7 60000; R10663=0 timeout 850 $B --exact boolean::holdings_rows::every_brick_booleans_face_holds_only_member_faces_on_its_plane --nocapture > $L/r10663-brick0.log 2>&1) &
(or 1 1 6 250000; or 0 2 2 100000; or 0 4 8 60000; R10663=1 timeout 850 $B --exact boolean::holdings_rows::every_brick_booleans_face_holds_only_member_faces_on_its_plane --nocapture > $L/r10663-brick1.log 2>&1) &
wait
$B --exact record_ties::r10663_cost --nocapture > $L/r10663-cost.log 2>&1
for m in 0 1 2 3 4 5 6; do echo "=== mutant $m"; for t in injective::presentation_rows::filled_corner_rows::a_filled_corner_is_parted_at_every_turn_and_an_overlap_at_none injective::presentation_rows::filled_corner_rows::a_filled_corner_is_read_on_planes_with_every_piece_on_one_shared_edge record_ties::a_corner_filled_in_the_faces_plane_is_shared_along_both_its_edges_and_only_there record_ties::a_union_filling_a_notchs_corner_in_its_faces_plane_finishes; do R10663=$m timeout 850 $B --exact $t 2>&1 | grep -E "^test (inj|rec)|panicked|^(over|filled|lean|face|edge|ε|left|laid)|finished in" ; done; done > $L/r10663-mut.log 2>&1
for e in 1e-6 1e-12; do for t in filled_corner; do CAD_TOLERANCE_EPS=$e $B $t 2>&1 | grep -E "^test"; done; done >> $L/r10663-mut.log 2>&1
echo end >> $L/r10663-mut.log
