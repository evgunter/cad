S=/tmp/claude-0/s/412461550215/scratchpad; export RUST_MIN_STACK=8388608
# one process per seed so that a slow document costs itself only
one() { timeout ${LIM:-60} $S/rh-$2 tubes $1 $(($1+1)) $3 > $S/t/$1.$2 2>/dev/null || echo "$1 $2 cut" >> $S/t/cut; }
export -f one; export S; mkdir -p $S/t
for w in $1; do seq $2 $3 | awk -v t=$6 "(\$1%5==3)==t" | xargs -P $4 -I{} bash -c "one {} $w $5"; done; echo TUBES $*
