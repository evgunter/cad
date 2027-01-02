#!/bin/bash
# run under the slot. $1: what
set -e
cd ~/.local/share/cad-work/ovoid/rev-c4
S=/tmp/claude-0/s/931986972901/scratchpad/c4
bin(){ # out args
 out=$1; shift
 cargo test -q -p profile --no-run --message-format=json "$@" 2>$S/$out.err | python3 -c "
import sys,json,shutil
for l in sys.stdin:
  try: m=json.loads(l)
  except: continue
  if m.get('reason')=='compiler-message' and m['message']['level']=='error': print(m['message']['rendered'])
  if m.get('executable') and m.get('profile',{}).get('test') and m['target']['name'] in ('profile','all'):
    shutil.copy(m['executable'],'$S/$out-'+m['target']['name']); print('built',m['target']['name'])
"
}
