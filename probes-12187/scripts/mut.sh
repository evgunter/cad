cd /root/.local/share/cad-work/review-12187/cad/crates/sweep
for m in $@; do echo "== mutant $m"; RV_MUT=$m timeout 300 /root/.local/share/cad-work/review-12187-target/debug/deps/rows-d5f564210b2ac6a9 --test-threads 2 2>&1 | grep -E "^test .*FAILED|^test result"; done
