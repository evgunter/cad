import sys,collections,re,math
n=sys.argv[1]
def rd(b):
    d={}
    for l in open(f'{n}.{b}.txt'):
        if l[:1].isdigit():
            i,r=l.split(' ',1); d[int(i)]=r
    return d
h,m=rd('ph'),rd('pm'); ok=lambda x:x[:3]=='ok '
lost=[i for i in m if ok(m[i]) and not ok(h.get(i,''))]; won=[i for i in h if ok(h[i]) and not ok(m.get(i,''))]
print(n,'both ok',sum(ok(h[i]) and ok(m.get(i,'')) for i in h),'lost',len(lost),'won',len(won))
print('  lost: head says',collections.Counter(h[i].split(' |')[0][:90] for i in lost).most_common(4)); print('  won: main said',collections.Counter(m[i].split(' |')[0][:90] for i in won).most_common(4))
sh=lambda x:float(re.search(r'sharp=(\S+)',x)[1])
for nm,s in(('lost',lost),('won',won)):
    v=sorted(sh(h[i]) for i in s); 
    if v: print('  ',nm,'joint angle min/med/max',v[0],v[len(v)//2],v[-1])
