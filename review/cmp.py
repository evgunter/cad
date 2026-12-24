import glob,re,sys
def load(v):
    d={}
    for f in glob.glob(f'/tmp/t/out/{v}-*.txt'):
        for l in open(f):
            k,_,r=l.partition(' | '); d[k.strip()]=r.strip()
    return d
def tm(v):
    d={}
    for f in glob.glob(f'/tmp/t/out/{v}-*.err'):
        for l in open(f):
            m=re.match(r'(.*) time ([\d.]+)',l)
            if m: d[m[1]]=float(m[2])
    return d
b,h=load('base'),load(sys.argv[1] if len(sys.argv)>1 else 'headnp'); tb,th=tm('base'),tm(sys.argv[1] if len(sys.argv)>1 else 'headnp')
k=[x for x in b if x in h]; same=0
for x in k:
    if b[x]==h[x]: same+=1
    else: print('DIFF',x,f'({tb.get(x)}s/{th.get(x)}s)\n   B',b[x][:420],'\n   H',h[x][:420])
print(len(k),'compared',same,'identical; time',sum(tb.get(x,0) for x in k),sum(th.get(x,0) for x in k)); print('base errs',sum('REFUSED' in b[x] for x in k),'head',sum('REFUSED' in h[x] for x in k), 'panic',sum('PANIC' in b[x] for x in k),sum('PANIC' in h[x] for x in k))
