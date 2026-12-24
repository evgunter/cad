import sys,json
def rd(p):
    o={}
    for l in open(p):
        n,_,r=l.partition(' ')
        try: o[n]=json.loads(r)
        except Exception: o[n]={'ERR':r.strip()[:120]}
    return o
h,b=rd(sys.argv[1]),rd(sys.argv[2])
same=0
for n in b:
    if n not in h: print('?',n); continue
    x,y=h[n],b[n]
    k=lambda r:(r.get('cells'),r.get('ties'),r.get('nh'),bool(r.get('ok')) , 'ERR' in r)
    if k(x)==k(y): same+=1; continue
    f=lambda r:('ERR '+r['ERR'][r['ERR'].find('failed'):][8:130]) if 'ERR' in r else f"cells{r['cells']} ties{r['ties']} v{r['v'][:12]} mv{r['mv']} {r['ok']} {r['wt']} {r['nh']}"
    print(n,'\n   base',f(y),'\n   head',f(x))
print('same',same,'of',len(b))
