source /home/user/probe5-scratch/env.sh
cd /home/user/cad
cargo nextest run -p editor-core --profile ci --no-run || { echo EXIT build; exit 1; }
for t in blend5_r1_probes::a_cone_on_cone_rim_mints_a_band_foot_though_it_has_no_planar_support loft_section_ids::a_lofted_half_turn_names_its_quarter_walls_after_the_whole; do
  n=${t%%::*}
  M30_PROBE_DIR=/home/user/probe5-scratch/fl/$n M30_IV=1 M30_TRACE=1 timeout 600 cargo nextest run -p editor-core --profile ci --no-capture -E "test(=$t)" > /home/user/probe5-scratch/fl/$n.log 2>&1
  echo "$n $?"
done
echo EXIT
