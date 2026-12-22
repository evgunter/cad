#!/bin/bash
# survey.sh BIN CRATE_DIR OUT PATTERN JOBS : every test of the files under
# CRATE_DIR/tests whose text matches PATTERN, one process each, 60 s and 4 GB a
# test, the logged gate ask cut to one pair. OUT.log keeps the ASKBOX lines
# (callers.py reads it), OUT.done one `test rc` line per test.
BIN=$1; CRATE=$2; OUT=$3; PAT=$4; JOBS=$5
rm -rf $OUT.d $OUT.done; mkdir -p $OUT.d
mods=$(cd $CRATE/tests && grep -lE "$PAT" *.rs | sed 's/\.rs$//' | paste -sd'|')
$BIN --list 2>/dev/null | sed -n 's/: test$//p' | grep -E "^($mods)::" > $OUT.tests
cd $CRATE; export BIN OUT
xargs -P $JOBS -I{} bash -c 'ulimit -v 4000000; f=$OUT.d/$(echo "{}" | md5sum | cut -c1-12); NEXTEST_TEST_NAME="{}" CAD_GATE_LOG=1 CAD_GATE_PAIRS=1 CAD_WIM_CAP=1 CAD_DOCBOX_OUT=$f RUST_MIN_STACK=8388608 timeout 60 $BIN --exact "{}" >/dev/null 2>&1; echo "{} $?" >> $OUT.done; [ -e $f ] && { grep -aP "\tASKBOX\t" $f > $f.a; rm $f; }' < $OUT.tests
cat $OUT.d/*.a > $OUT.log 2>/dev/null; rm -rf $OUT.d; wc -l $OUT.tests $OUT.log; awk '{print $NF}' $OUT.done | sort | uniq -c
