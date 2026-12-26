from g6 import *
L=open(S+'/g7.cases').read().split('\n')[:-1]; o=open(S+'/g7.out').read().split('\n')
r0=subprocess.run([f'{S}/tp-head/release/reader-head'],input='\n'.join(f"{l.split()[0]} 10.0 b plane 10 "+l.split(' ',1)[1].replace(' | ',' ') for l in L if '|' in l),capture_output=True,text=True).stdout.split('\n')
T=collections.Counter(); ex=[]
for l,s,z in zip(L,o,r0):
    if 'seg Crossing | reader 1 point, took in 0' not in s: continue
    e=float(l.split()[0]); parts=[p.split() for p in l.split(' ',1)[1].split(' | ')]; A,B,C=[(p[0],*map(float,p[1:])) for p in parts]
    V=(mpf(A[3]),mpf(A[4])); d=[[y for y in seconds(A,x,V) if y[0]>10*e] for x in(B,C)]
    if not all(d): continue
    f=ask([(e,10.,'10',A,B)],'h2')[0]
    T[e,'width' if B!=C else 'points','judge wrong' if 'Err' in s else 'judge ok','929b '+z[:20]]+=1
    ex.append((min(x[-1][0] for x in d)/e,e,B!=C,max(abs(p-q) for p,q in zip(B[1:],C[1:]))/e,d[0][-1][1]/e,'Err' in s,z[:20],l,f[:110]))
for k,v in sorted(T.items()): print(v,k)
for e in(1e-6,1e-9,1.37e-12):
    for w in(0,1):
        for x in sorted([x for x in ex if x[1]==e and x[2]==w],key=lambda x:-x[0])[:3]: print('d/eps %.4g eps %g box %s width/eps %.3g depth/eps %.3g'%x[:5],'judge Err',x[5],'929b',x[6],x[7],'\n     f64:',x[8])
