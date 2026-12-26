S=/tmp/claude-0/s/180141680748/scratchpad; R="bash $S/run2.sh"; cd /home/user/cad; git checkout -q --detach acbf37122c6bb0654b4d6149db4ee7b1b3745132
$R t_brep_new.log -p geom-brep --no-capture -E 'test(torn_walls_side)+test(quad::cover)'
$R t_topo_new.log -p topo --test '*' --no-capture -E 'test(a_wall_torn)+test(slow_side)'
$R t_topo_lib.log -p topo --lib --no-capture -E "test(slow_side)+test(recourse)+test(validate::)"
$R t_step.log -p step-import
for e in 1e-6 1.37e-12; do export CAD_TOLERANCE_EPS=$e; $R t_step_$e.log -p step-import -E 'test(a_wall_torn)+test(slow_side)'; $R t_brep_$e.log -p geom-brep -E 'test(closed_seam)+test(chart_cover)+test(quad::cover)'; $R t_topo_$e.log -p topo --test '*' -E 'test(a_wall_torn)+test(seam)'; done; unset CAD_TOLERANCE_EPS
$R t_brep.log -p geom-brep
CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/lane-target cargo clippy --workspace --exclude viewer --all-targets --features topo/test-support --keep-going -- -D warnings > $S/t_clippy.log 2>&1; echo "DONE $?" >> $S/t_clippy.log
scripts/run-gates.sh > $S/t_gates.log 2>&1; echo "DONE $?" >> $S/t_gates.log
git checkout -q --detach 62649ee0aeabd6704e2edf458b378017981b1978
c() { export CAD_COUNT=$S/clos_$1.tsv; }
c brep; $R u_brep.log -p geom-brep
c topo_t; $R u_topo_t.log -p topo --test '*'
c topo; $R u_topo.log -p topo --lib
c sweep; $R u_sweep.log -p sweep
c import; $R u_import.log -p step-import
export CARGO_BUILD_JOBS=2; c ec; $R u_ec.log -p editor-core
