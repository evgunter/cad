import sys,re,collections
# per doc: order agreement and inclusion-exclusion of volumes
def key(x):
    return ' '.join([x.split()[1].split('/')[0] if 0 else '']+x.split()[3:5])+' %.4f'%float(re.search(r'V(\S+)',x)[1]) if x.startswith('BODY') else x[:40]
def go(fn):
    L={}
    last={}
    for l in open(fn):
        p=l.rstrip('\n').split(' ',2)
        if len(p)<3: continue
        tag,op,res=p; L[(tag,op)]=res
        m=re.match(r'(.*/r(?:true|false))u',tag)
        if m and res.startswith('BODY'): last[m[1]]=key(res)
    n=c=bad=ob=kd=0
    def vol(x):
        if x=='EMPTY': return 0.
        m=re.search(r'V(\S+)',x) if x.startswith('BODY') else None
        return float(m[1]) if m else None
    docs={t.rsplit('/',1)[0] for t,_ in L}
    for d in sorted(docs):
        for r in ('rfalse','rtrue'):
            u,i,s,s2=[L.get((d+'/'+r+t,o)) for t,o in(('ap','Union'),('ap','Intersect'),('ap','Subtract'),('pa','Subtract'))]
            if None in(u,i,s,s2): continue
            u,i,s,s2=map(vol,(u,i,s,s2))
            if None in(u,i,s,s2): continue
            n+=1
            if abs(u-i-s-s2)>1e-4 : bad+=1; print('VOL',d,r,u,i,s,s2)
        a,b=last.get(d+'/rfalse'),last.get(d+'/rtrue')
        if a and a==b:
            for t in('ap','pa'):
                for o in('Union','Intersect','Subtract'):
                    x,y=L.get((d+'/rfalse'+t,o)),L.get((d+'/rtrue'+t,o))
                    if x is None or y is None: continue
                    c+=1
                    if key(x)!=key(y):
                        ob+=1; print('ORD',d,t,o,x[:150],'|',y[:150])
    print(fn,'vol checked',n,'bad',bad,'order checked',c,'differ',ob)
for f in sys.argv[1:]: go(f)
