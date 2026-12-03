#!/bin/bash
SP=/tmp/claude-0/-home-user-cad/07bc111c-d557-50dc-8590-dc66c5a18e38/scratchpad
cd $1
export CARGO_TARGET_DIR=/home/user/door-target CARGO_PROFILE_DEV_OPT_LEVEL=1
TESTS="a_tiny_lune_on_a_wide_sphere_reads_its_own_extent rehome_rings_lune a_seam_region_carrying_both_poles a_seam_region_covering_the_sphere_twice m5_pr9c_sphere_doors verbs_sphsph_chart sphere_face_flips_are_refused a_loops_lift_runs_through_its_poles a_cone_with_a_ball_or_a_cone_in_every_order a_boolean_on_a_pole_touching_octant a_mirrored_body_is_its_image a_ball_resting_at_a_point_builds_its_closed_forms self_intersection_proves_injectivity"
cargo test -p sweep --test all --no-run -j2 > $SP/door-$2-build.log 2>&1 || { echo BUILD FAIL; exit 1; }
for t in $TESTS; do
  TMP_GATE=1 timeout 3000 cargo test -p sweep --test all -- --nocapture --test-threads 2 --include-ignored "$t::" > $SP/door-$2-$t.log 2>&1
  echo "$t: $(grep -E '^test result' $SP/door-$2-$t.log)"
done
echo DONE
