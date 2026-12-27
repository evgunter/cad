cd /tmp/claude-0/s/048966761900/scratchpad
for e in 1e-9 1e-6 1.37e-12; do CAD_TOLERANCE_EPS=$e RB_N=8000 RB_SEED=3 RB_TILT=1 ./rd-sec --nocapture abreast > ab_$e.log 2>&1; done
CAD_TOLERANCE_EPS=1e-9 RB_N=300 RB_SEED=1 ./rd-sec --nocapture cones > co_1e-9.log 2>&1
CAD_TOLERANCE_EPS=1e-9 RB_N=300 RB_SEED=1 RB_ROUND=1 ./rd-sec --nocapture cones > co_round.log 2>&1
CAD_TOLERANCE_EPS=1e-6 RB_N=500 RB_SEED=2 ./rd-sec --nocapture cones > co_1e-6.log 2>&1
CAD_TOLERANCE_EPS=1.37e-12 RB_N=200 RB_SEED=4 ./rd-sec --nocapture cones > co_1e-12.log 2>&1
