S=/tmp/claude-0/s/796588781816/scratchpad; cd $S; export S; mkdir -p l1 y1 y2 y3
# main's answers held from the last look
for t in 1 2 3; do cp z$t/*.off z$t/*.off.t y$t/; done
export POSES=1
t0=$(date +%s)
for f in lune pinned lune-ring pinned-ring; do echo "$f on none"; echo "$f off rest_off"; done | xargs -P 4 -L1 bash -c 'PROBE_MUT=$2 timeout 900 $S/probe_final "$0" > "$S/l1/$0.$1" 2> "$S/l1/$0.$1.t" || echo "TIMEOUT $0 $1"'
echo "LOFTS $(( $(date +%s) - t0 )) s"
t0=$(date +%s)
one() { t=$1; p=$2; for f in $(ls z$t/*.on); do echo "$t $p $(basename "$f" .on)"; done; }
{ one 1 2; one 2 1; one 3 1; } | xargs -P 4 -L1 bash -c 'POSES=$1 timeout 600 $S/probe_final "$2" > "$S/y$0/$2.on" 2> "$S/y$0/$2.on.t" || echo "TIMEOUT $2"'
echo "FAMILIES $(( $(date +%s) - t0 )) s"; echo ALLDONE
