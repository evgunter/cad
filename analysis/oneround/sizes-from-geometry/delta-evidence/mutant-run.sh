#!/bin/bash
cd /home/user/wt/mut2
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/tgt/mut2
ALL='-p geom-core -p geom-brep -p topo -p editor-core -p sweep'
run(){ m=$1; shift; SFG_MUT=$m cargo nextest run --profile ci --no-fail-fast "$@" > /home/user/mut2/$m.log 2>&1; echo "$m $(grep -E '^\s+Summary' /home/user/mut2/$m.log)" >> /home/user/mut2/summary.txt; }
NOSFG='not test(/sfg_/)'
# whole topo+geom-brep+geom-core for the cheap ones; sweep where the site is sweep-reached
for m in NONE W1 W2 NEGC NEGW RA L2 L05 FANL2 FANL05 FANC2 FANC05 S1 S2 S3; do run $m -p geom-core -p geom-brep -p topo -E "$NOSFG"; done
for m in MATE_DOOR MATE_CALL; do run $m -p geom-core -p editor-core -E "$NOSFG"; done
for m in SWEEP_NONE APEX PANIC_WALL PANIC_CONE; do run $m $ALL -E "$NOSFG"; done
echo DONE >> /home/user/mut2/summary.txt
#!/bin/bash
cd /home/user/wt/mut2
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/tgt/mut2
run(){ m=$1; SFG_MUT=$m cargo nextest run --profile ci --no-fail-fast -p geom-core -p geom-brep -p topo -p editor-core -p sweep -E 'not test(/sfg_/)' > /home/user/mut2/$m.log 2>&1; echo "$m $(grep -E '^\s+Summary' /home/user/mut2/$m.log)" >> /home/user/mut2/summary.txt; }
for m in PANIC_CONE PANIC_WALL APEX; do run $m; done
echo DONE >> /home/user/mut2/summary.txt
