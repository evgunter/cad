. ./env.sh
cd $W/rev-w3/crates/profile
P="boxed_joint_fuzz::a_joint_cleared boxed_joint_fuzz::an_outline plane_differential::a_ plane_differential::what validate::round_legs"
for m in 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do
 for eps in 1e-9 1e-6; do export CAD_TOLERANCE_EPS=$eps
 a=$(cd $W/rev-w3/crates/geom-brep; W3_MUT=$m timeout 400 $S/gb_mut curve_pair::in_one_plane_rows curve_pair::apart_rows --test-threads 1 2>&1 | grep "^test .*FAILED\|^    curve\|test result" | sort -u | tr '\n' ' ')
 b=$(W3_MUT=$m timeout 600 $S/prof_mut $P --test-threads 1 2>&1 | grep "^test .*FAILED\|^    [a-z_]*::\|test result" | sort -u | tr '\n' ' ')
 echo "MUT $m eps $eps GB: $a || PROF: $b"
 done
done
echo MUTDONE
