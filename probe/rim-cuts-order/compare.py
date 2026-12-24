import re,collections,glob
def load(t):
    d={}
    for f in glob.glob(f'/home/user/out/{t}.*'):
        if f.endswith('txt'): continue
        tag=f.split('/')[-1][len(t)+1:]
        for l in open(f):
            if l.startswith('POSE'):
                _,k,r=l.split(' ',2); d[(tag,k)]=r.strip()
    return d
h,b=load('head'),load('base'); K=h.keys()&b.keys()
def sp(r):
    o=[]
    for x in r.split(' | ')[1:]:
        d,u=x.split(' => '); m=re.search(r'\((?:Cylinder, (?:Sphere|Torus)|(?:Sphere|Torus), Cylinder)\):(\w+)',d)
        o.append((m and m.group(1),u))
    return r.split(' | ')[0],o
c=collections.Counter(); lost=[];jr=collections.Counter(); sym=collections.Counter(); jb=0
ex=[]
for k in K:
    hd,x=sp(b[k]); _,y=sp(h[k])
    sym['main',x[0][0]==x[1][0]]+=1; sym['head',y[0][0]==y[1][0]]+=1
    for o,(p,q) in enumerate(zip(x,y)):
        c[(p[1].split()[0],q[1].split()[0])]+=1
        jb+=p[0]=='Junction'
        if p[1].startswith('built')!=q[1].startswith('built') or (p[1].startswith('built') and p[1]!=q[1]): lost.append((k,hd,o,p,q))
        if p[0]=='Junction' and q[0]!='Junction': jr[re.sub(r'r=\S+ kind=\d ','',hd)]+=1; ex.append((k,hd,o,p,q))
print(len(K),'poses; main junctions',jb); print(c); print('built differs',len(lost),lost[:12]); print('J->R by',jr); print(sym)
for e in ex[:6]: print(e)
sel=sorted({(k[0],k[1]) for k,*_ in ex if k[0].startswith('1e-9') or k[0].startswith('more')})
parts=collections.defaultdict(list)
for t,k in sel: p,i=k.split('.'); parts[p].append(i)
open('/home/user/sel.txt','w').write('\n'.join(f'{p} {",".join(v)}' for p,v in parts.items())+'\n')
