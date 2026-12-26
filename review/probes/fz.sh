S=/tmp/j4; cd /home/user/cad/crates/profile
for i in $(seq $1 $2); do h=$(printf '0x%016x' $((i*1000003+17))); for t in every_draw_of every_rival_of every_joint_of a_joint_that_the_instance; do
 CAD_FUZZ_SEED=$h CAD_TOLERANCE_EPS=${3} $S/ptests plane_differential::$t > $S/fz.$3.$i.$t 2>&1 && { echo "ok $3 $t" >> $S/fzz.$3.log; rm $S/fz.$3.$i.$t; } || echo "FAIL $3 $h $t" >> $S/fzz.$3.log
done; done
