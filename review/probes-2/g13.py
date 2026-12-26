from g6 import *
m=pickle.load(open(S+'/g3.meta','rb')); s=open(S+'/g3.seg').read().split('\n'); r=[]
for x,y in zip(m,s):
    if x[3]=='f' and x[4]<=18 and y=='Crossing':
        g,e=gap(*x[10][3:5]); hu=x[7]*x[0]/x[4]; r.append((x[4],float(g/hu),x[6]/x[0],x[0],x[1],text(x[10][3]),text(x[10][4])))
for z in sorted(r,key=lambda z:-z[1]): print('deep hu %.3g extreme hu %.3g d/eps %.3g eps %g'%z[:4],*z[4:])
