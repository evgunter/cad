# run.sh bin eps seed from n out : skips a case that dies
S=/tmp/claude-0/s/916472194214/scratchpad; bin=$1 eps=$2 seed=$3 from=$4 n=$5 out=$6; end=$((from+n)); : > $out
ulimit -v 2500000
while [ $from -lt $end ]; do
  K7_OUT=$out.p K7_EPS=$eps K7_SEED=$seed K7_FROM=$from K7_N=$((end-from)) timeout 50 $bin review_k7_dump >/dev/null 2>&1
  k=$(wc -l < $out.p); head -n $k $out.p >> $out; from=$((from+k)); [ $from -lt $end ] && { echo "$from|DIED||||" >> $out; from=$((from+1)); }
done; rm -f $out.p
