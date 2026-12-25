import re,sys,collections,math
C=collections.Counter();W=[];seed=None;ref=collections.Counter()
for f in sys.argv[1:]:
  for l in open(f):
    if l.startswith('SEED|'): seed=l[5:].strip()
    elif l.startswith('REFUSED'): ref[l.strip()[:60]]+=1
    elif l.startswith('JOIN|'):
      p=l.strip().split('|'); d=dict(x.split('=',1) for x in p[2:])
      v=lambda k:(float(d[k][5:-1]) if d[k].startswith('Some') else (float(d[k]) if d[k][:1] in '-0123456789' and d[k] else None))
      s,b,w=v('S'),v('B'),v('W')
      C[(p[1],'closed' if d['closed']=='true' else 'open','stated' if d['stated']=='true' else 'apart','S' if s is not None else '-','B' if b is not None else '-','W' if w is not None else '-')]+=1
      if s is not None and d['closed']=='false': W.append((seed,p[1],s,b,w,v('mS'),v('mW'),v('tw'),v('gw')))
for k,n in sorted(C.items()): print(n,k)
print('refusals',sum(ref.values()),ref.most_common(6))
new=[x for x in W if x[3] is None]
print('open joins carried by statement',len(W),'of them bits said no (walked before):',len(new))
if W:
  print('max |S-W|',max((abs(x[2]-x[4]) for x in W if x[4] is not None),default=None),'max miss S',max(x[5] for x in W),'max miss W',max((x[6] for x in W if x[6] is not None),default=None))
  print('max |tw-gw| mod 2pi',max((abs((x[7]-x[8]+math.pi)%(2*math.pi)-math.pi) for x in W if x[1]!='Line' and x[7] is not None and x[8] is not None),default=None))
for x in sorted(new,key=lambda x:-(x[5] or 0))[:12]: print(x)
