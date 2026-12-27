S=/tmp/claude-0/s/048966761900/scratchpad; cd ~/.local/share/cad-work/review-d/crates/geom-brep
while pgrep -f x2.sh >/dev/null; do sleep 2; done
RA_FAULT=44 CAD_TOLERANCE_EPS=1e-6 RB_N=60 $S/ge-lib --nocapture rd_lost > $S/x_44.log 2>&1
$S/ge-lib --nocapture rd_rod > $S/x_rod.log 2>&1
CAD_TOLERANCE_EPS=1e-9 RB_N=300 RB_SEED=1 $S/re-sec --nocapture cones > $S/x_cones.log 2>&1
CAD_TOLERANCE_EPS=1e-9 RB_ROUND=1 RB_N=300 RB_SEED=1 $S/re-sec --nocapture cones > $S/x_conesr.log 2>&1
CAD_TOLERANCE_EPS=1.37e-12 RB_N=60 RB_SEED=2 timeout 900 $S/ge-lib --nocapture rd_lost > $S/x_lost_2.log 2>&1
CAD_TOLERANCE_EPS=1e-6 RB_N=150 RB_SEED=3 timeout 900 $S/ge-lib --nocapture rd_lost > $S/x_lost_3.log 2>&1
for f in 0 72 73 74; do echo "== $f"; RA_FAULT=$f timeout 900 $S/ge-lib coverage a_thin_ pair_section::ruling abreast 2>&1 | grep "FAILED\|test result"; done
echo DONE
