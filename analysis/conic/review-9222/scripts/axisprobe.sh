#!/bin/bash
W=~/.local/share/cad-work/review-9222
cd $W/mut
cargo nextest run -p editor-core --no-capture -E 'test(/the_lanes_record_alike_at_the_nominal_interval::die_composed$/)' > $W/axisprobe.log 2>&1
echo "exit=$?" >> $W/axisprobe.log
