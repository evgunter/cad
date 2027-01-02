. ./env.sh
until grep -q BOX2DONE $S/q5.log; do sleep 3; done
x(){ timeout 1200 bash -c ". $S/env.sh; r $1 $2"; }
for k in 0 2 4; do for b in base2 head2; do W3_KIND=$k W3_LANE=0 W3_N=300 x $b w3_ways | grep WAYS | sed "s/^/$b /"; done; done
for eps in 1e-6 1.37e-12; do for b in base2 head2; do CAD_TOLERANCE_EPS=$eps W3_SEED=9 W3_N=3000 x $b w3_census | grep CENSUS > $S/cen2.$b.$eps; done; echo "census $eps lines $(wc -l < $S/cen2.head2.$eps) differ $(diff $S/cen2.base2.$eps $S/cen2.head2.$eps | grep '^<' | wc -l)"; done
W3_LANE=2 W3_N=300000 W3_SEED=8 x head2 w3_figures | tr -d '\n '; echo
for eps in 1e-6 1.37e-12; do CAD_TOLERANCE_EPS=$eps W3_N=300000 x head2 w3_figures | tr -d '\n '; echo; CAD_TOLERANCE_EPS=$eps W3_N=5000 x head2 w3_built_figures | grep -v "^BIG\|FIG.*BIG" | tr -d '\n ' | tail -c 1500;echo; done
cd $W/rev-w3/crates/geom-brep
for eps in 1e-9 1e-6; do echo "GB $eps"; CAD_TOLERANCE_EPS=$eps timeout 3000 $S/gb_mut curve_pair:: --test-threads 1 2>&1 | grep "FAILED\|test result"; done
cd ../profile
for eps in 1e-9 1e-6; do echo "PROF $eps"; CAD_TOLERANCE_EPS=$eps timeout 2000 $S/head2 --test-threads 1 --skip boxed_joint_fuzz::a_joint_of 2>&1 | grep "FAILED\|test result"; CAD_TOLERANCE_EPS=$eps timeout 2000 $S/all_mut --test-threads 1 2>&1 | grep "FAILED\|test result"; done
echo Q6DONE
