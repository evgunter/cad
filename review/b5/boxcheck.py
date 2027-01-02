import json,sys,copy
from flint import arb
from oracle import truth
C={json.loads(l)['id']:json.loads(l) for l in open('A.json')}
for w in ('1e-13','1e-11','1e-09','1e-07'):
    f='Bx.'+w.replace('e-0','e-'); n=miss=0; worst=0
    for l in open(f):
        p=l.split()
        if p[0]!='b': continue
        c=C[int(p[1])]; s=int(p[2])
        if s==1 and c['head'][1]==1.: continue
        b=list(map(float,p[3:]))
        for u in (-1,-.5,.5,1):
            d=copy.deepcopy(c); h=arb(w)*arb(u)*arb('0.999999')
            if s<7: d['head'][s]=arb(d['head'][s])+h
            else:
                j=s-7; L=[q for _,pl in d['loops'] for q in pl]; L[j//3]['n'][j%3]=arb(L[j//3]['n'][j%3])+h
            r=truth(d)[1][s]; sg=-1 if c['against'] else 1
            for t,lo,hi in ((float(r[0]),b[0],b[1]),(sg*float(r[1]),b[2],b[3])):
                n+=1; m=max(lo-t,t-hi)
                if m>1e-15*abs(t): miss+=1; worst=max(worst,m)
    print(w,n,'miss',miss,worst)
