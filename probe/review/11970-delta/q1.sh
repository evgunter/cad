S=/home/user/rv-11970-scratch; exec > $S/q1.log 2>&1
for w in head main; do $S/run.sh $w 1e-9 curv 0 900 3; done
for w in head main; do $S/run.sh $w 1e-9 keels 0 1200 3; done
$S/run.sh head 1e-9 blame 0 2400 3
for e in 1e-6 1.37e-12; do $S/run.sh main $e own 0 2400 3; done
for w in head main; do $S/run.sh $w 1e-6 curv 1000 600 3; $S/run.sh $w 1.37e-12 curv 2000 600 3; done
for w in head main; do $S/run.sh $w 1e-9 own 10000 6000 3 ; mv $S/out/own.1e-9.$w.txt $S/out/ownB.1e-9.$w.txt; done
echo done
