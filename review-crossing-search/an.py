import sys,re,collections
rows=[]
for l in open(sys.argv[1]):
    if not l.startswith('S '): continue
    d=dict(kv.split('=',1) for kv in l.split()[3:] if '=' in kv)
    d['x'],d['y']=l.split()[1:3]
    rows.append(d)
print('searches',len(rows))
c=collections.Counter()
def iv(s):
    if ',' in s:
        a,b=s.split(','); return float(a),float(b)
    return s
worst=[];tests=collections.Counter()
for d in rows:
    n,o=iv(d['new']),iv(d['old'])
    c['hard']+=int(d['hard'])>0; c['soft']+=int(d['soft'])>0; c['wrong']+=int(d['wrong'])>0
    if int(d['hard'])>0 or int(d['wrong'])>0 or int(d['soft'])>0: print('VIOL',d)
    k=('same' if n==o else 'new=%s old=%s'%(n if isinstance(n,str) else 'iv', o if isinstance(o,str) else 'iv'))
    if isinstance(n,tuple) and isinstance(o,tuple) and n!=o:
        ln,lo=n[1]-n[0],o[1]-o[0]
        sup = n[0]<=o[0] and n[1]>=o[1]; sub= n[0]>=o[0] and n[1]<=o[1]
        k='wider' if sup else ('narrower' if sub else 'shifted')
        worst.append((ln/lo if lo>0 else float('inf'),ln,lo,d))
    c[k]+=1
    c['told %s->%s'%(d['told_old'],d['told_new'])]+=1
    if float(d['famw'])>1e-8: c['family(pointwidth>1e-8)']+=1
    c['maxnread']=max(c['maxnread'],int(d['nread'])); c['maxoread']=max(c['maxoread'],int(d['oread']))
    if d['told_old']!=d['told_new']: tests[(d['test'],d['told_old'],d['told_new'],d['x'],d['y'])]+=1
for k,v in sorted(c.items()): print(' ',k,v)
worst.sort(key=lambda w:-w[0])
print('largest length ratios new/old:')
for r,ln,lo,d in worst[:8]: print('  %.3f new_len=%.3e old_len=%.3e nread=%s oread=%s told %s->%s %s/%s famw=%s %s'%(r,ln,lo,d['nread'],d['oread'],d['told_old'],d['told_new'],d['x'],d['y'],d['famw'],d['test']))
print('told changes by test:')
for k,v in tests.most_common(40): print('  ',v,k)
