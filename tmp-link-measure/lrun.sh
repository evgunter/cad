# lrun.sh BIN OUT LIST DOOR(0/1)
cd /home/user/base-cmp/crates/editor-core; export RUST_MIN_STACK=8388608 REVIEW_ONLY=$3; ulimit -v 5000000; [ "$4" = 1 ] && export LINK_DOOR=1
$1 --ignored --nocapture --exact review_10503_members::link_where_each_leaf_parts > $2 2>&1
