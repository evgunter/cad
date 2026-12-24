import glob,collections
m={}
for d in('base1','sbase1'):
    import os
    for f in os.listdir('runs/'+d):
        t=None
        for l in open(f'runs/{d}/{f}'):
            w=l.split()
            if w[:1]==['T']:t=w[1:3]
            if w[:1]==['C']:
                s=int(w[3])/max(int(w[2]),1)
                if s>m.get(w[1],(0,))[0]:m[w[1]]=(s,int(w[2]),int(w[3]),t)
import json;json.dump(m,open('shares.json','w'))
b=collections.Counter()
for n,x in m.items(): b['reached' if x[0]>=1 else 'half or more' if x[0]>=.5 else 'an eighth or more' if x[0]>=.125 else 'less']+=1
print(len(m),b)
for n,x in sorted(m.items(),key=lambda z:z[1][0]):
    if x[0]<1: print(f'{x[0]:.2f} {n} {x[2]}/{x[1]}',end='; ')
print(); print('REACHED', '; '.join(f'{n} {x[2]}/{x[1]}' for n,x in sorted(m.items()) if x[0]>=1))
