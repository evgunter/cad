# usage: shard.sh BIN OUT SEED FROM TO
BIN=$1; OUT=$2; S=$3; F=$4; TO=$5; cd /home/user/base-cmp/crates/editor-core; ulimit -v 4500000
while [ $F -lt $TO ]; do
  REVIEW_SEED=$S REVIEW_FROM=$F REVIEW_DRAWS=$((TO-F)) $BIN --ignored --nocapture --exact review_10503_members::link_where_each_leaf_parts > $OUT.part 2>&1; ok=$?
  cat $OUT.part >> $OUT; [ $ok = 0 ] && break
  L=$(grep "^DOC" $OUT.part | tail -1 | awk '{print $3}'); [ -z "$L" ] && L=$((F-1)); echo "DOC $S $((L+1)) KILLED" >> $OUT; F=$((L+2))
done; echo finished >> $OUT
