# live.sh <pattern>: interval operations counted so far on the test thread
B=/home/user/lane-target/release/deps/all-17edfbcc65ec910a
O=$(cat /home/user/ops.off 2>/dev/null || (nm $B | grep -i 'steps3OPS' | head -1 | cut -d' ' -f1 | tee /home/user/ops.off))
S=$(readelf -lW $B | awk '$1=="TLS"{print $6, $NF}')
set -- "$1" $S
p=$(pgrep -f "deps/all-17edfbcc65ec910a --exact $1" | tail -1)
sz=$(( ($2 + $3 - 1) / $3 * $3 ))
gdb -q -batch -p $p -ex 'set debuginfod enabled off' -ex "thread apply all x/4gu \$fs_base - $sz + 0x$O" 2>/dev/null | grep -A3 '^Thread' | grep -E '^0x' | awk '{print $2+$3, $0}' | sort -rn | head -3
ps -o etimes,cputimes -p $p | tail -1
