cd ~/.local/share/cad-work/review-b/crates/sweep
for f in "$@"; do RA_FAULT=$f timeout 1500 /tmp/claude-0/s/048966761900/scratchpad/rc drill_crosses twins:: wall_clear --skip never_clear --skip not_let_by --test-threads 1 > /tmp/claude-0/s/048966761900/scratchpad/rcf_$f.log 2>&1
echo "$f red: $(grep 'FAILED$' /tmp/claude-0/s/048966761900/scratchpad/rcf_$f.log | grep '^test ' | sed 's/test \(.*\) \.\.\. FAILED/\1/' | tr '\n' ' ') | $(grep 'test result' /tmp/claude-0/s/048966761900/scratchpad/rcf_$f.log | cut -c1-130)"; done; echo DONE
