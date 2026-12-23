import pickle,sys
R=pickle.load(open('/tmp/selection-form-A/ref.pkl','rb'));sys.path.insert(0,'/tmp/selection-form-A');import ref
i={'base':0,'raw':1,'wp':2,'iv':3}[sys.argv[1]];w=sys.argv[2];n=int(sys.argv[3]);kk=int(sys.argv[4]) if len(sys.argv)>4 else None
import collections;c=collections.Counter()
for r in R:
    v=r[3][3*i];e=r[0];g=r[4]
    hit={'fZ':v=='Z' and g>e+64*r[5],'fT':v=='T' and g<10*e-64*r[5],'und':v=='E' and g>20*e,'uz':v=='E' and g<e-64*r[5],'hZ':v=='Z' and r[7]>1.5*e+64*r[5],'hu':v=='E' and r[7]>20*e}[w]
    if hit and kk in(None,r[2]):
        c[r[2],r[1],e]+=1
        if n>0:
            n-=1; P=ref.parse(r[6])[4]; cs=ref.crits(P,r[2]); print('kind',r[2],'fam',r[1],e,'gap/e %.4g shift/e %.4g'%(g/e,r[7]/e),' '.join(r[3]),'lev',[ '%.6g'%float(x) for x in ref.levels(P)],'crit',sorted(['%.6g'%float(x[2]) for x in cs]),'R %.3g'%P[3],r[6].split('|')[2][:330])
print(sorted(c.items()))
