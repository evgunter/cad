# flake.sh <binary> <test> <first> <last>: reds over fixed seeds at effort 1
cd /home/user/r11730-head/crates/geom-brep; export RUST_MIN_STACK=8388608; r=0; n=0; seeds=""; t0=$SECONDS
for s in $(seq $3 $4); do [ $((SECONDS-t0)) -gt 45 ] && break; n=$((n+1))
 o=$(CAD_FUZZ_SEED=$s $1 --exact $2 2>&1) || { r=$((r+1)); seeds="$seeds $s[$(echo "$o" | grep -o 'drawn: .*' | head -1)]"; }; done
echo "$n seeds from $3 (eps ${CAD_TOLERANCE_EPS:-default}): $r red:$seeds"
