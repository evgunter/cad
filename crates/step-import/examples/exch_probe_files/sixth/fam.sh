# fam.sh bin crate family from n orders eps tag
cd /tmp/claude-0/s/872811338648/scratchpad/$2/crates/editor-core
T=probe_families; [ $3 = disc ] && T=probe_discs
CAD_TOLERANCE_EPS=$7 PROBE_FAMILY=$3 PROBE_FROM=$4 PROBE_N=$5 PROBE_ORDERS=$6 timeout 3000 ../../../$1 --ignored --nocapture --exact emit_union_borders::probe_parts::$T > ../../../pb/$8_$3_$4_$7.txt 2>/dev/null
