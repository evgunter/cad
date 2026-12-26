# sweep.sh <m|h> <from> <to> <step>
S=/tmp/claude-0/s/412461550215/scratchpad; export RUST_MIN_STACK=8388608
B=$S/rh-main; [ $1 = h ] && B=$S/rh-head
for ((i=$2;i<$3;i+=$4)); do for f in arcplug corners tilt holes; do
timeout 200 $B $f $i $((i+$4)) > $S/o/$f.$i.$1 2>/dev/null || echo "rc $? $f $i"; done; done; echo SWEPT $*
