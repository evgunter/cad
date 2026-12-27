import glob,os,collections
import sys
L=sys.argv[1].rstrip('/')+'/gen/'
def load(t,f):
    d={}
    for l in open(f'{L}{t}/{f}'):
        p=l.rstrip('\n').split('\t')
        if len(p)<3: d[p[0]]=p[1:];continue
        d[(p[0],p[1])]=p[2:]
    return d
tot=collections.Counter()
for f in sorted(os.path.basename(x) for x in glob.glob(L+'branch/*.tsv')):
    m,b=load('main',f),load('branch',f); c=collections.Counter()
    for k in m.keys()|b.keys():
        x,y=m.get(k),b.get(k); step=k[1]=='step'
        if step:
            sx,sy=(x or ['absent'])[0],(y or ['absent'])[0]
            c['step',sx,sy]+=1
            if sx=='built' and sy!='built': print('LOST',f,k[0],y)
            if sx==sy=='built' and abs(float(x[1])-float(y[1]))>1e-9: print('VOLUME',f,k,x,y)
            if sx!='built' and sy=='built': print('  gained',f,k[0],(x or ['absent',''])[1][:90])
        elif x and y:
            sil=lambda v:'SILENT' if v[0]=='SILENT' else 'named'
            c['turned','lune' if ' lune ' in k[1] else 'other',sil(x),sil(y)]+=1
            if sil(x)!=sil(y): print('  TURN',f,k,x,y)
    print(f,dict(c)); tot+=c
print('ALL'); [print(n,k) for k,n in sorted(tot.items())]
