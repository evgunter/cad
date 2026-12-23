import pickle,collections,os
for e in ('1e-12','1e-09','1e-06'):
    if not os.path.exists(f'brk_{e}.pkl'): continue
    rows=pickle.load(open(f'brk_{e}.pkl','rb')); A=[l.split() for l in open(f'brk_{e}.A')]; print(e,len(rows),len(A))
    c=collections.Counter(); bad=[]
    for r,a in zip(rows,A):
        t=r['tag']
        if t.startswith(('merging','cone, core')): continue
        g=float(r['gap']/r['p'].zero); far='1e6' if 'far1e+06' in t else '1e3' if 'far1000' in t else 'near'
        tr='Z' if g<=1 else 'T' if g>=10 else 'band'; c[far,tr,a[1]]+=1
        if (a[1]=='T' and g<10) or (a[1]=='Z' and g>1): bad.append((far,r['p'].kind,a[1],round(g,3),t[:60]))
    for k in sorted(c): print('  ',k,c[k])
    print('  off verdicts',len(bad),bad[:14])
