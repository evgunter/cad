import glob
from collections import Counter
R={'new':{},'old':{}}
for f in glob.glob('res4/*'):
    w=f.split('/')[1][:3]
    for l in open(f):
        if l.startswith('SEED'):
            _,k,e,s,o=l.split(None,4); R[w][(k,float(e),int(s))]=o.strip()[:75]
        elif l.startswith('CUT'): print(w,l.strip())
for k in '0567 89'.replace(' ',''):
    n=[x for x in R['new'] if x[0]==k]; o=R['old']
    print('kind',k,'new',len(n),'old',sum(x[0]==k for x in o),Counter((o.get(x,'-'),R['new'][x]) for x in n).most_common(12))
    for x in n:
        if x in o and o[x]!=R['new'][x]: print('   changed',x,o[x],'->',R['new'][x])
