S=/tmp/claude-0/s/180141680748/scratchpad; R="bash $S/run2.sh"; cd /home/user/cad
c() { export CAD_COUNT=$S/count_$1.tsv; }
c sweep; $R n_sweep.log -p sweep
c topo_t; $R n_topo_t.log -p topo --test '*'
c topo_lib; $R n_topo_lib.log -p topo --lib
export CARGO_BUILD_JOBS=2
c ec; $R n_ec.log -p editor-core
c import; $R n_import.log -p step-import
c sweep_slow; $R n_sweep_slow.log -p sweep --run-ignored default --ignore-default-filter
c topo_slow; $R n_topo_slow.log -p topo --ignore-default-filter -E 'test(pcurves::)+test(spline)+test(nurbs)+test(replace_face)'
for e in 1e-6 1.37e-12; do export CAD_TOLERANCE_EPS=$e; c sweep_$e; $R n_sweep_$e.log -p sweep; c topo_$e; $R n_topo_$e.log -p topo --test '*'; done
