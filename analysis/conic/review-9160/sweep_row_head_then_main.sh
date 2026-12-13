#!/bin/bash
cd /home/user/cad
T='test(a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form)'
git checkout -q --detach 6ee4535ffb98569f2dc650505dc02af8b10fa863
cargo nextest run -p sweep --ignore-default-filter -E "$T" --no-capture > ~/.local/share/cad-work/review-9160/sweep-head.log 2>&1
git checkout -q --detach origin/main
cargo nextest run -p sweep --ignore-default-filter -E "$T" --no-capture > ~/.local/share/cad-work/review-9160/sweep-main.log 2>&1
git checkout -q --detach 6ee4535ffb98569f2dc650505dc02af8b10fa863
echo done > ~/.local/share/cad-work/review-9160/sweep.done
