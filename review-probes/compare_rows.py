import sys,re,collections
def rd(f):
    o={}
    for l in open(f):
        if l.startswith('ROW'):
            p=l.split(None,3); o[(p[1],p[2])]=p[3].strip()
    return o
a,b=rd(sys.argv[1]),rd(sys.argv[2])
print(len(a),len(b),len(set(a)&set(b)))
c=collections.Counter(); reg=[]
def ok(x): 
    m=re.search(r'\b(in|out) ok (\S+)',x); return m and (m[1],float(m[2]))
def nm(x): return re.sub(r'^.*door ','',x)[:60]
for k in sorted(set(a)&set(b),key=lambda k:(int(k[0]),k[1])):
    x,y=ok(a[k]),ok(b[k]); d='in' if ' in ' in ' '+a[k] else 'out'
    if x and y: c[(d,'both ok','same' if abs(x[1]-y[1])<1e-8 else 'DIFF')]+=1; 
    elif y and not x: c[(d,'REGRESSION',nm(a[k]))]+=1; reg.append((k,a[k][:150],b[k][:60]))
    elif x: c[(d,'gained',nm(b[k]))]+=1
    else: c[(d,'both refuse', nm(a[k])[:24]+' <- '+nm(b[k])[:24])]+=1
    if x and y and abs(x[1]-y[1])>=1e-8: reg.append((k,a[k][:100],b[k][:100]))
for k,v in c.most_common(): print(v,k)
for r in reg: print(r)
