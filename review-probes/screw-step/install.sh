# $1 tree, $2 head|base
set -e; G=$1/crates/geom-brep/src; S=/root/rv/src
mkdir -p $G/offset_meters $G/curve_pair/walk
cp $S/cells_probe.rs $G/offset_meters/probe_rv.rs; cat $S/shim_$2.rs >> $G/offset_meters/probe_rv.rs
cp $S/walk_probe.rs $G/curve_pair/walk/probe_rv.rs
grep -q probe_rv $G/offset_meters.rs || printf '\n#[cfg(test)]\nmod probe_rv;\n' >> $G/offset_meters.rs
grep -q probe_rv $G/curve_pair/walk.rs || printf '\n#[cfg(test)]\nmod probe_rv;\n' >> $G/curve_pair/walk.rs
if [ -f $S/class_probe.rs ]; then cp $S/class_probe.rs $G/edge_wedge/probe_rv.rs; grep -q probe_rv $G/edge_wedge.rs || printf '\n#[cfg(test)]\nmod probe_rv;\n' >> $G/edge_wedge.rs; fi
I=$1/crates/step-import/src
mkdir -p $I/recognize; cp $S/recog_probe.rs $I/recognize/probe_rv.rs
grep -q probe_rv $I/recognize.rs || printf '\n#[cfg(test)]\nmod probe_rv;\n' >> $I/recognize.rs
if [ -f $S/import_times.rs ]; then cp $S/import_times.rs $1/crates/step-import/examples/rv_times.rs; fi
if [ -f $S/rv_screws.rs ]; then cp $S/rv_screws.rs $1/crates/step-import/examples/rv_screws.rs; fi
if [ -f $S/rv_band.rs ]; then cp $S/rv_band.rs $1/crates/step-import/examples/rv_band.rs; fi
