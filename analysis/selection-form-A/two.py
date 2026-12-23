import pickle,sys,collections
D='/tmp/selection-form-A/'
R=[r for t in sys.argv[1:] for r in pickle.load(open(D+f'ref_{t}.pkl','rb'))]
# r: eps,?,kind,verdicts..,gap(4),noise(5),line(6),shift(7)
print(len(R),'poses; example verdict field',R[0][3])
for name,i in (('hybrid',0),('+c',3),('+c pt',6)):
    for k in range(3):
        q=[r for r in R if r[2]==k]
        if not q: continue
        v=lambda r:r[3][i]; e=lambda r:r[0]
        n=lambda f:sum(1 for r in q if f(r))
        us=sorted(float(r[3][i+1]) for r in q)
        print(f"{name:7} kind {k} n {len(q)} T wrong {n(lambda r:v(r)=='T' and r[4]<10*e(r)-16*r[5])} Z wrong {n(lambda r:v(r)=='Z' and r[4]>e(r)+16*r[5])} | E: gap>10.1e {n(lambda r:v(r)=='E' and r[4]>10.1*e(r))} gap>20e {n(lambda r:v(r)=='E' and r[4]>20*e(r))} shift>10.1e {n(lambda r:v(r)=='E' and r[7]>10.1*e(r))} shift>25e {n(lambda r:v(r)=='E' and r[7]>25*e(r))} gap<.9e {n(lambda r:v(r)=='E' and r[4]<.9*e(r))} | us med {us[len(us)//2]:.0f} mean {sum(us)/len(us):.0f} max {us[-1]:.0f}")
