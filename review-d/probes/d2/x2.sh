S=/tmp/claude-0/s/048966761900/scratchpad; cd ~/.local/share/cad-work/review-d/crates/geom-brep
$S/ge-lib --nocapture rd_bound > $S/x_bound0.log 2>&1 &
for e in 1e-6 1e-9; do CAD_TOLERANCE_EPS=$e RB_N=60 $S/ge-lib --nocapture rd_lost > $S/x_lost_$e.log 2>&1; done
wait
for f in 72 73 74; do RA_FAULT=$f timeout 200 $S/ge-lib --nocapture rd_bound > $S/x_bound$f.log 2>&1; done
echo DONE
