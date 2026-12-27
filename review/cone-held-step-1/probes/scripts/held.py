import sys,re,collections
def L(f):
    d={}
    for l in open(f):
        p=l.rstrip('\n').split('\t')
        if len(p)>4: d[p[0]]=p
    return d
a=L('logs/head-1e-9.out'); b=L(sys.argv[1]); c=collections.Counter(); out=[]
def nums(s): return [(m[0],m[1]) for m in re.findall(r'([A-Za-z]+)([^;]*);',s)]
for k,q in b.items():
    if k not in a: continue
    p=a[k]; g=k.split('/')[0]
    if p[1]!=q[1]: c[g,'status']+=1; out.append((k,p[1],p[4][:60],p[5][:90] if len(p)>5 else '','->',q[1],q[4][:80],q[5][:140] if len(q)>5 else '')); continue
    x,y=nums(p[4]),nums(q[4]); bad=len(x)!=len(y)
    for (t,u),(v,w) in zip(x,y):
        if t!=v: bad=True;continue
        try: 
            fu,fw=float(u),float(w); bad|=abs(fu-fw)>(2e-2 if t=='M' else 2e-6)*(abs(fu)+1e-6)
        except ValueError: bad|=u!=w and t!='Verr'
    if bad: c[g,'sum']+=1; out.append((k,p[4],'->',q[4]))
    elif p[1]=='ERR' and re.sub(r'[-\d.e]+','#',p[5])!=re.sub(r'[-\d.e]+','#',q[5]): c[g,'errtext']+=1; out.append((k,p[5],'->',q[5]))
    else: c[g,'same']+=1
print(dict(c))
for o in out[:int(sys.argv[2])]: print(' '.join(o))
