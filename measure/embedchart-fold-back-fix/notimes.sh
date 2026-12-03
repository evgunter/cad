#!/bin/bash
B=$(ls -t /home/user/fold-measure-target/debug/deps/all-* | grep -v '\.d$' | head -1)
cd /home/user/fold-measure/crates/sweep
pair() { t=$1
  s=$(date +%s); env TMP_PR8050=1 timeout 900 $B --exact $t >/dev/null 2>&1; r=$?; b="before rc=$r $(( $(date +%s)-s ))s"
  s=$(date +%s); timeout 900 $B --exact $t >/dev/null 2>&1; r=$?; echo "$b | after rc=$r $(( $(date +%s)-s ))s | $t"
}
export -f pair; export B
printf '%s\n' a_partner_across_a_lofted_wall_is_joined_on_its_section_value::a_ball_across_two_close_arcs_of_a_lofted_wall_passes_the_carry_and_the_join germ_interior_oval::the_corner_bar_builds_its_lenses the_door_reads_seam_regions_as_tier_3_does::the_door_names_the_flipped_face_tier_3_names_the_tilted_ball_against_the_turned_rod the_door_reads_seam_regions_as_tier_3_does::the_door_names_the_flipped_face_tier_3_names_the_unit_ball_against_the_turned_rod | xargs -P 2 -I{} bash -c "pair {}"
