# run.sh NAME [nextest args]; env CAP_SCALE CAP_ONLY pass through
S=/tmp/claude-0/s/919140844830/scratchpad; . $S/env.sh; cd /home/user/cad-switch
export CAD_FUZZ_SEED=${CAD_FUZZ_SEED-1}; n=$1; shift; rm -rf $S/runs/$n; mkdir -p $S/runs/$n; export CAP_LOG=$S/runs/$n
P="${PK:--p geom-core -p geom -p geom-brep -p topo -p profile -p mesh -p sweep -p editor-core}"
timeout ${T:-3600} cargo nextest run --profile ${PROF:-ci} --no-fail-fast $P "$@" > $S/runs/$n.log 2>&1; echo "exit $?" >> $S/runs/$n.log
