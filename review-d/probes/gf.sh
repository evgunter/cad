cd ~/.local/share/cad-work/review-d/crates/geom-brep
for f in 0 1 2 3 4 5 6 7 20 21 22 23 24 25 26 27 28 29 40 41 42 43; do
a=$(RA_FAULT=$f timeout 400 /tmp/claude-0/s/048966761900/scratchpad/gd-all elliptic 2>&1 | grep "^test .*FAILED\|test result" | sed 's/test //')
b=$(RA_FAULT=$f timeout 600 /tmp/claude-0/s/048966761900/scratchpad/gd-lib elliptic pair_section::ruling abreast coverage a_thin_drill --skip rd_ 2>&1 | grep "^test .*FAILED\|test result" | sed 's/test //')
echo "== $f"; echo "$a" | cut -c1-150; echo "$b" | cut -c1-150; done; echo DONE
