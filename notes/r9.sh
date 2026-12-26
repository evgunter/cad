S=/tmp/claude-0/s/180141680748/scratchpad; R="bash $S/run2.sh"; cd /home/user/cad
for e in 1e-6 1.37e-12; do
CAD_TOLERANCE_EPS=$e $R k_eps_$e.log -p topo --lib -E 'test(pcurves::)'; done
$R k_topo_slow.log -p topo --lib --ignore-default-filter -E 'test(pcurves::)+test(boolean::sectors)+test(bound_side)+test(vtxfac)+test(cone_fuzz)+test(link::)'
for e in 1e-6 1.37e-12; do CAD_TOLERANCE_EPS=$e $R k_beps_$e.log -p geom-brep --lib -E 'test(nurbs_iso::)'; done
$R k_brep_slow.log -p geom-brep --lib --ignore-default-filter -E 'test(contact::)+test(edge_wedge::)+test(dihedral::)+test(pcurve_cache::)+test(nurbs_iso::)'
$R k_topo_t.log -p topo --test '*'
for m in joint-step-unmeasured joint-exit-held open-gap-skips-the-fits fit-gap-as-defect every-fit-gap-is-fit-gap; do PCERT_RADIAL_PAIR_MUTANT=$m $R k_mut_$m.log -p topo --lib -E 'test(pcurves::)'; done
export CARGO_BUILD_JOBS=2
$R k_sweep.log -p sweep
$R k_ec.log -p editor-core
$R k_ec_slow.log -p editor-core --ignore-default-filter -E 'test(refusal_concision_chains)+test(a_tilted_cut_is_read_through_the_door_interval)+test(boss_union)+test(crossing_slots)+test(die_pips)+test(plate_param)+test(kiss_carry)+test(revalue_corpus)'
for d in tour wild; do (cd demos/$d; CARGO_TARGET_DIR=/home/user/lane-target cargo clippy --all-targets -- -D warnings) > $S/k_demo_$d.log 2>&1; echo "DONE $?" >> $S/k_demo_$d.log; done
