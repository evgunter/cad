import sys,re,collections
f=sys.argv[1]
c=collections.Counter(); loose=collections.Counter(); doors=[]; ms=collections.Counter()
for l in open(f):
    if not l.startswith('PROBE ') or 'OWN-BAND' in l: continue
    if ' DOOR ' in l: doors.append(l.strip()[:110]); continue
    m=re.match(r'PROBE (.*) q=(\S+) d=\S+ => (\S+?)(\(.*\))?(part|faces)? #ms=(\d+)',l)
    if not m: print('??',l); continue
    what,q,tag,_,_,t=m.groups(); q=float(q)
    side='past' if q>1 else 'inside'
    c[(side,tag)]+=1; ms[side]+=int(t)
    if q>1 and tag!='EMBEDDED': loose[(re.sub(r'slab\(.*?\) ','slab ',what),tag)]+=1
print(dict(c)); print('ms',dict(ms)); print('doors',len(doors)); [print(' ',d) for d in doors]
if len(sys.argv)>2:
    for k,v in sorted(loose.items()): print('  LOOSE',v,k)
