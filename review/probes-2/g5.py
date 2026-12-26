from g2 import *
m=pickle.load(open(S+'/g3.meta','rb')); s=open(S+'/g3.seg').read().split('\n'); T=collections.Counter(); ex=[]
for x,y in zip(m,s):
    c='round' if x[4]<=18 else 'touch'; T[x[0],c,y]+=1
    if y=='Crossing': ex.append((c,x,y))
for k,v in sorted(T.items()): print(k,v)
for c,x,y in sorted(ex,key=lambda z:-z[1][4])[:8]: print(c,y,x[0],x[1],x[3],'hu %.3g rise %.3g d %.3g deep/eps %.3g past %.3g off %.3g'%x[4:10],x[2],text(x[10][3]),'|',text(x[10][4]))
