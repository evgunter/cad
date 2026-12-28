#!/bin/bash
# lintC.sh <tree> <base target> <SCOPE>: the ci.yml lint job's clippy step (censuses left out) and rustdoc step, as the tree's own ci.yml spells them
set -o pipefail
cd $1; export RUNNER_TEMP=/root/work/rt; rm -rf /root/work/rt; mkdir -p $RUNNER_TEMP; W=$RUNNER_TEMP/target; cp -a $2 $W
export CARGO_TARGET_DIR=$W TIER=all SCOPE="$3" TOOLKIT=false
[ "$3" = all ] || TIER=closure
python3 - "$1" <<'P' > $RUNNER_TEMP/steps.sh
import re,sys
s=open(sys.argv[1]+'/.github/workflows/ci.yml').read()
def step(name):
    i=s.index('- name: '+name); j=s.index('run: |',i); k=s.index('\n',j)+1; out=[]
    m=re.search(r'\n      - name:|\n  [a-z]',s[k:]); body=s[k:k+m.start()]
    return '\n'.join(l[10:] for l in body.split('\n'))
c=step('clippy (--all-features)').replace('target "$copy"','$CARGO_TARGET_DIR "$copy"').replace('-d target','-d $CARGO_TARGET_DIR').replace('cp -a target','cp -a $CARGO_TARGET_DIR')
open('/root/work/rt/clippy.sh','w').write(c)
try: d=step('rustdoc (the doc gate')
except Exception: d='scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit'
if 'doc-gate' not in d: d='scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit'
open('/root/work/rt/doc.sh','w').write(d)
P
( while :; do free -m | awk 'NR==2{print $3}'; sleep 1; done > $RUNNER_TEMP/mem ) & M=$!
T=$SECONDS; bash -e -o pipefail $RUNNER_TEMP/clippy.sh > $RUNNER_TEMP/clippy.log 2>&1 </dev/null; echo "clippy step exit $? in $((SECONDS-T)) s"
T2=$SECONDS; bash -e $RUNNER_TEMP/doc.sh > $RUNNER_TEMP/doc.log 2>&1 </dev/null; echo "doc step exit $? in $((SECONDS-T2)) s; both $((SECONDS-T)) s"
kill $M; echo "peak memory in use $(sort -n $RUNNER_TEMP/mem | tail -1) MB"; du -sh $RUNNER_TEMP
