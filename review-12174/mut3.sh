S=/root/.local/share/cad-work/review-12174-scratch; cd $S; X=$(ls -t ../review-12174-target/px/debug/deps/all-* | grep -v "\.d$" | head -1)
for m in 1 2 3 4 19 5 7 8 9 10 11 12 13 14 15 16 17 20 21 22 23; do echo "M$m rows: $(MUT=$m timeout 120 bin/px2 rows | grep RED | cut -c5-60 | tr '\n' ' ')"; done
for m in 0 1 2 3 4 19 5 7 8 9 10 11 12 13 14 15 16 17 20 21 22 23; do echo "M$m bodies: $(MUT=$m timeout 200 $X --test-threads=2 shell_smooth a_typed_tangent 2>&1 | grep -E "FAILED$|test result" | sed 's/^test [a-z_]*:://; s/ \.\.\. FAILED//' | cut -c1-60 | tr '\n' ' ')"; done; echo ALLDONE
