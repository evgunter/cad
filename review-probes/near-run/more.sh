#!/bin/bash
cd /home/user/cad
. /root/.local/share/cad-work/near-run-review/env.sh
O=/root/.local/share/cad-work/near-run-review/out/more; mkdir -p $O
P="-p topo -p geom -p geom-brep -p geom-core -p sweep"
N="cargo nextest run $P --profile ci --no-fail-fast"
# (a) samples count, claim 13
for s in 2 8 64; do for k in 2 30; do NR_SAMPLES=$s NR_CAP=$k timeout 200 $N --ignore-default-filter --no-capture -j 1 -E 'package(topo) & test(/review_probe_thin_caps/)' 2>&1 | grep "\[probe\]" | sed "s/^/samples=$s /" >> $O/samples.txt; done; done
# (e) cap rows and old count at three eps
for e in 1e-9 1e-6 1e-12; do for m in none oldcount; do CAD_TOLERANCE_EPS=$e NR_MUT=$m timeout 600 $N --ignore-default-filter -j 4 -E 'package(topo) & test(/cap_rows::a_|a_face_wholly_within/)' > $O/cap_${e}_$m.log 2>&1; echo "eps=$e mut=$m: $(grep -E '^\s+(FAIL|SIGTERM)' $O/cap_${e}_$m.log | awk '{print $NF}' | sort -u | tr '\n' ' ') | $(grep Summary $O/cap_${e}_$m.log | cut -c1-80)" >> $O/cap_eps.txt; done; done
# (b) claim 14 traces
for t in a_band_across_a_rods_seam_is_embedded_in_every_pose a_lens_of_two_spheres_holds_at_both_scalars_read_in_its_poses a_thin_tube_turned_off_its_stored_pose_is_embedded a_thin_tube_whose_halves_share_both_seams_is_embedded review_arm_vs_reach_probes::review_curved split_tangent_edge_curved a_thin_bar_turned_about_two_axes_gets_through_the_join; do
  NR_TRACE=1 timeout 900 $N --ignore-default-filter --no-capture -j 1 -E "package(sweep) & test(/$t/)" > $O/trace_$t.log 2>&1
  echo "== $t: $(grep Summary $O/trace_$t.log | cut -c1-80)" >> $O/trace14.txt
  grep "^\[nr\]" $O/trace_$t.log | sed 's/cuts=[0-9]*//; s/read=[0-9]*//; s/low=[0-9.e+-]*//; s/live=[0-9]*//' | sort | uniq -c >> $O/trace14.txt
  echo "   max cuts: $(grep -o 'cuts=[0-9]*' $O/trace_$t.log | cut -d= -f2 | sort -n | tail -1)  max witness read: $(grep -o 'read=[0-9]*' $O/trace_$t.log | cut -d= -f2 | sort -n | tail -1)" >> $O/trace14.txt
done
# (d)+(g) differential head vs asks-off over the injectivity suites (fast set) and the red sweep row
for m in none noasks; do
  NR_MUT=$m timeout 1500 $N -j 4 -E '(package(sweep) & test(/self_intersection_proves_injectivity|review_arm_vs_reach_probes|a_tied_vertex|wedge_end_doors|a_lune_on_a_cap/)) | (package(topo) & test(/injective|clearance|revolved_notch|fin_crown|seamless/))' > $O/diff_$m.log 2>&1
  grep -E '^\s+(FAIL|SIGTERM|TIMEOUT)' $O/diff_$m.log | awk '{print $NF}' | sort -u > $O/diff_$m.fail
  grep -E '^\s+PASS' $O/diff_$m.log | awk '{gsub(/[\[\]s]/,"",$3); print $NF, $3}' | sort > $O/diff_$m.times
  NR_MUT=$m timeout 300 $N --ignore-default-filter -j 2 -E 'package(sweep) & test(/review_curved_unions_refuse_departure/)' > $O/redrow_$m.log 2>&1
done
echo ALLDONE > $O/done
