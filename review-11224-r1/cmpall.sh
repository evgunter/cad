cd ~/.local/share/cad-work/r1; H=""; M=""
for m in $(ls out/$1*-main-*.txt); do h=${m/-main-/-head-}; [ -f $h ] && H="$H $h" && M="$M $m"; done
python3 cmp.py $H $M
