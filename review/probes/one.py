import sys; sys.path.insert(0,'/tmp/claude-0/s/931986972901/scratchpad/n4')
from orc import *
eps=float(sys.argv[1]); rows=[l for l in sys.stdin.read().splitlines() if l.strip()]
for r,o in zip(rows,run('/tmp/claude-0/s/931986972901/scratchpad/n4/nb','review_n4_bool::n4_bool',rows,eps,'one')): print(r[:110],'\n   =>',o[:int(sys.argv[2]) if len(sys.argv)>2 else 420])
