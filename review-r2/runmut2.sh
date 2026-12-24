for m in turn sense tie cross slideoff slide1 slide.7 part runback feetturn short nostrut strutkeep widths wideposed; do
 echo "== $m"; R2_MUT=$m timeout 900 ./topot --test-threads=1 an_edge_on_a_marched an_edge_no_one a_marched_sections_end move_mapped_endpoint_rows 2>&1 | grep "FAILED\|test result" | sort -u
done; echo done
