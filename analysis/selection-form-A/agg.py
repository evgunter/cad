import pickle,sys
D='/tmp/selection-form-A/';R=[r for f in sys.argv[1:] for r in pickle.load(open(D+f'ref_{f}.pkl','rb'))]
print('fams',sorted({r[1] for r in R}),len(R))
for m,i in (('base',0),('raw',1),('wp',2)):
  for e in (1e-6,1e-9,1e-12):
    Q=[r for r in R if r[0]==e]
    print(m,e,[sum(r[2]==q for r in Q) for q in range(3)],*[(n,[sum(r[2]==q and f(r) for r in Q) for q in range(3)]) for n,f in (('T gap<10e',lambda r:r[3][3*i]=='T' and r[4]<10*r[0]-16*r[5]),('T shift<10e',lambda r:r[3][3*i]=='T' and r[7]<10*r[0]-16*r[5]),('Z shift>e',lambda r:r[3][3*i]=='Z' and r[7]>r[0]+16*r[5]),('Z gap>e',lambda r:r[3][3*i]=='Z' and r[4]>r[0]+16*r[5]),('E shift>10',lambda r:r[3][3*i]=='E' and r[7]>10*r[0]),('E shift>20',lambda r:r[3][3*i]=='E' and r[7]>20*r[0]),('E gap>20',lambda r:r[3][3*i]=='E' and r[4]>20*r[0]),('E gap<e',lambda r:r[3][3*i]=='E' and r[4]<r[0]))])
    for q in range(3):
        u=sorted(float(r[3][3*i+1]) for r in Q if r[2]==q) or [0]; print('     us med/mean/max',q,round(u[len(u)//2]),round(sum(u)/len(u)),round(u[-1]))
z=[r for r in R if r[3][6]=='Z' and r[4]>r[0]+16*r[5]]; import collections; print('wp Z beyond critical gap: by family',collections.Counter(r[1] for r in z),'max shift/e',max([r[7]/r[0] for r in z],default=0)); print(' base there',collections.Counter(r[3][0] for r in z))
w=[r for r in R if r[3][6]=='T' and r[7]<10*r[0]]; print('T under 10e by u*size',sorted([(10*r[0]-r[7])/r[5] for r in w])[-3:])
w=[r for r in R if r[3][6]=='E' and r[7]>20*r[0]];print('E shift/e >20',sorted(collections.Counter((r[2],r[1]) for r in w).items()),max([r[7]/r[0] for r in w],default=0))
