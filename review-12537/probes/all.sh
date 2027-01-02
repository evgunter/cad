P=/tmp/claude-0/s/048966761900/scratchpad/probes-d/i; cd /root/.local/share/cad-work/review-d/crates/sweep
for s in "1e-9 210" "1e-6 210" "1.37e-12 120"; do set -- $s; e=$1; T=900 RB_N=$2 RB_SEED=31 CAD_TOLERANCE_EPS=$e bash $P/par.sh v$e walls > $P/v$e.sum 2>&1; done
