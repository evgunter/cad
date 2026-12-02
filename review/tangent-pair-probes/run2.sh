cd /home/user/cad
for m in chord2; do
  cp /tmp/claude-0/-home-user-cad/669f31be-89aa-58a9-9b17-d38cc3eac6ad/scratchpad/probe_injective.rs crates/topo/src/injective.rs
  python3 /tmp/claude-0/-home-user-cad/669f31be-89aa-58a9-9b17-d38cc3eac6ad/scratchpad/mut/mutate.py $m; echo "=== $m"
  cargo nextest run -p topo --lib --no-capture -E 'test(a_side_grazing)' 2>&1 | grep -E "heading under|^\s+(PASS|FAIL) |panicked at|Summary"
done
for m in tilt tiltheading; do
  cp /tmp/claude-0/-home-user-cad/669f31be-89aa-58a9-9b17-d38cc3eac6ad/scratchpad/probe_injective.rs crates/topo/src/injective.rs
  python3 /tmp/claude-0/-home-user-cad/669f31be-89aa-58a9-9b17-d38cc3eac6ad/scratchpad/mut/mutate.py $m; echo "=== FULL $m"
  cargo nextest run -p topo --lib --no-fail-fast > /tmp/claude-0/-home-user-cad/669f31be-89aa-58a9-9b17-d38cc3eac6ad/scratchpad/mut/full_$m.log 2>&1; grep -E "^\s+FAIL |Summary" /tmp/claude-0/-home-user-cad/669f31be-89aa-58a9-9b17-d38cc3eac6ad/scratchpad/mut/full_$m.log | sort -u | head -60
done
cp /tmp/claude-0/-home-user-cad/669f31be-89aa-58a9-9b17-d38cc3eac6ad/scratchpad/probe_injective.rs crates/topo/src/injective.rs
echo DONE2
