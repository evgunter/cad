# samp.sh TREE CASE N : N stack samples of one drive, by gdb, evenly spaced
cd /home/user/swp-out; T=$1; C=$2; N=$3
b=$(cat bin.$T); cd /home/user/swp-$T/crates/editor-core
ZZ_SET=every ZZ_LEAVES=1 ZZ_CASE="$C" RUST_MIN_STACK=8388608 $b zz_sweep::zz_case --exact --nocapture > /home/user/swp-out/samp.$T.out 2>&1 &
P=$!; O="/home/user/swp-out/samp.$T.$C"; : > "$O"
while ! grep -q '^== ' /home/user/swp-out/samp.$T.out; do sleep 0.2; done; sleep 1
for i in $(seq $N); do kill -0 $P 2>/dev/null || break; echo "#### $i" >> "$O"; gdb -p $P -batch -nx -ex 'set print frame-arguments none' -ex 'thread apply all bt' >> "$O" 2>/dev/null; sleep ${4:-0.3}; done
wait $P
