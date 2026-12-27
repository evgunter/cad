#!/bin/bash
R=~/.local/share/cad-work/review-cone-held; cd $R/mut
export CARGO_TARGET_DIR=$R/target-mut-test CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
for m in inverse_chart foot_base tip meridian section_circle on_surface on_surface_nappe gradient; do
 MUT=$m cargo nextest run --cargo-profile dev --profile ci --no-fail-fast -j 4 --failure-output never --status-level fail --final-status-level none -p geom -p geom-brep -E 'test(cone) | test(nappe) | test(apex) | test(held) | test(enclosing_patch) | test(circle) | package(geom)' > $R/logs/mut-$m.log 2>&1
 echo "$m: $(grep Summary $R/logs/mut-$m.log) :: $(grep 'FAIL' $R/logs/mut-$m.log | awk '{print $NF}' | sort -u | head -4 | paste -sd' ')"
done
