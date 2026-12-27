cd /tmp/claude-0/s/048966761900/scratchpad
CAD_TOLERANCE_EPS=1e-9 RB_N=60 RB_SEED=2 ./rd-sec --nocapture marched > ma_1e-9.log 2>&1
CAD_TOLERANCE_EPS=1e-6 RB_N=200 RB_SEED=3 ./rd-sec --nocapture marched > ma_1e-6.log 2>&1
CAD_TOLERANCE_EPS=1e-6 RB_N=150 RB_SEED=9 RB_CARRY=150 ./rd-sec --nocapture cones > cc_1e-6.log 2>&1
