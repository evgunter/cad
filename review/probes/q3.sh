. ./env.sh
x(){ timeout 900 bash -c ". $S/env.sh; r $1 $2"; }
# validate base/head
for eps in 1e-9 1e-6 1.37e-12; do export CAD_TOLERANCE_EPS=$eps; for b in base2 head2; do W3_N=3 x $b w3_validates > $S/val.$b.$eps; done; done
echo VALDONE
# the oracle can go red: mutants under w3_boxes
export CAD_TOLERANCE_EPS=1e-9
for m in 0 1 2 4 9 10 12 14 15; do for k in 0 2; do for l in 0 1; do W3_MUT=$m W3_KIND=$k W3_LANE=$l W3_WIDE=0 W3_SEED=5 W3_N=4000 W3_SECS=30 x head2 w3_boxes | grep "W3 kind" | sed "s/^.*W3/MUT $m W3/" | cut -c1-330; done; done; done
echo ORADONE
for eps in 1e-9 1e-6 1.37e-12; do export CAD_TOLERANCE_EPS=$eps
for s in 101 102; do for k in 1 3 0 2 4; do for lane in 1 0; do for wide in 0 1; do
[ $s = 102 ] && [ $lane = 0 ] && [ $k != 0 ] && [ $k != 2 ] && continue
W3_KIND=$k W3_LANE=$lane W3_WIDE=$wide W3_SEED=$s W3_N=30000 W3_SECS=45 x head2 w3_boxes | grep "W3 kind\|FAULT i" | cut -c1-1200
done; done; done; done; done
echo BOX2DONE
