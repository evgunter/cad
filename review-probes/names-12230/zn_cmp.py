"""zn_cmp.py <dir> <set>...: PR against main, name by name"""
import sys,glob,re,collections
def L(d,w,s):
    st={};nm=collections.defaultdict(dict)
    for f in glob.glob(f'{d}/o-{w}-{s}-?.txt'):
        for l in open(f,errors='replace'):
            p=l.rstrip('\n').split('\t')
            if p[0]=='X': st[p[1],p[2]]='X '+p[3]
            elif p[0]=='P': st[p[1],'*']='PANIC '+p[2]
            elif p[0]=='B': st[p[1],p[2]]='B '+p[3]
            elif p[0]=='N': nm[p[1],p[2]][p[4]]=(p[3],p[5])
    return st,nm
sh=lambda x:re.sub(r'<\d+>|\d+v\d+|-?\d+\.\d+(e-?\d+)?','#',x)[:170]
d=sys.argv[1]; verbose='-v' in sys.argv
for s in [a for a in sys.argv[2:] if a[0]!='-']:
    (hs,hn),(bs,bn)=L(d,'head',s),L(d,'base',s); c=collections.Counter(); chg=[]; new=collections.defaultdict(list); order=[]
    for k in sorted(set(hs)|set(bs)):
        h,b=hs.get(k,'-'),bs.get(k,'-')
        if h[0]=='B' and b[0]=='B':
            c['both']+=1
            if h!=b: c['BODY DIFFERS']+=1; print('BODY',k,h,'|',b)
            if hn[k]!=bn[k]:
                c['names changed']+=1; chg.append(k)
            else: c['names same']+=1
        elif h[0]=='B': c['gain']+=1; new[sh(b)].append(k)
        elif b[0]=='B': c['LOST']+=1; print('LOST',k,h[:300])
        else:
            c['neither']+=1
            if sh(h)!=sh(b): c['refuses otherwise']+=1; print('REF',k,h[:260],'| main',b[:200])
        if h.startswith('PANIC') or b.startswith('PANIC'): print('PANIC',k,h[:160],'|',b[:160])
    for k in hn:   # one order against the other
        a=k[1]; m=re.match(r'=([IU])(.*)$',a)
        if m and ''.join(sorted(m[2]))==m[2]:
            for k2 in hn:
                if k2[0]==k[0] and k2!=k and k2[1][1]==m[1] and sorted(k2[1][2:])==sorted(m[2]):
                    f=lambda t:{re.sub(r'<(\d+)>','<#>',n)+str(v) for n,v in t.items()}
                    c['orders agree' if f(hn[k])==f(hn[k2]) else 'ORDERS DIFFER']+=1
                    if f(hn[k])!=f(hn[k2]): order.append((k,k2))
    print('==',s,dict(c))
    for w,v in new.items(): print('  gained',len(v),'| main said:',w,'|',*v[0],*v[-1])
    print('  changed:',[' '.join(k) for k in chg][:40]); print('  orders:',order[:8])
