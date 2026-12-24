for m in turn sense tie cross slideoff slide1 slide.7 part runback feetturn alike crossings widths over short nofoot nonode nodefoot nodeany netcentre wholeturn inside nostrut strutkeep; do
 echo "== $m"; R2_MUT=$m timeout 900 ./rows --test-threads=2 shell_pipe_tee a_cone_moves mitred_wall_alone 2>&1 | grep "FAILED\|test result" | sort -u
done; echo done
