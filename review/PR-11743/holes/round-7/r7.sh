# r7.sh BIN EPS < list: status by file
B=$1; E=$2; NOVOL=1 CAD_TOLERANCE_EPS=$E xargs -P 4 -I{} timeout 90 $B read {} 2>/dev/null | awk -F'\t' '{print $2"\t"$1"\t"$3"\t"substr($0,1,420)}' | sort
