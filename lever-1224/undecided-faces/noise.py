# faceted cone with corners rounded: groups by link rule; edge shift a Zero-linked merge causes
import numpy as np, math
e=1e-6
def go(n,rd):
    P=np.array([[2e-3*math.cos(2*math.pi*i/n),2e-3*math.sin(2*math.pi*i/n),0] for i in range(n)]); P=np.round(P/rd)*rd
    ap=np.array([0,0,5e-3]); N=[]
    for i in range(n):
        v=np.cross(P[(i+1)%n]-P[i],ap-P[i]); N.append(v/np.linalg.norm(v))
    st=lambda i,j: max(abs(np.dot(P[(j+1)%n]-ap,N[i])),abs(np.dot(P[j]-ap,N[i])))
    pr=[max(st(i,(i+1)%n),st((i+1)%n,i))/e for i in range(n)]
    for nm,lim in(('Zero',1),('not two',10)):
        cut=[i for i in range(n) if pr[i]>lim]
        if not cut: print(n,rd,nm,'one run of all, unheld ->',n);continue
        faces=0;worst=0;L=len(cut)
        for a in range(L):
            s=cut[a]+1; m=((cut[(a+1)%L]-cut[a]-1)%n)+1 if L>1 else n
            r=[(s+k)%n for k in range(m)]
            ks=[k for k in r if max(st(k,j) for j in r)<=e]
            if m>1 and ks:
                faces+=1;k=ks[0]
                # rim end of the edge with the next face, against the vertex it had
                for j,v in((( r[-1]+1)%n,(r[-1]+1)%n),((r[0]-1)%n,r[0])):
                    d=np.cross(N[k],N[j]); 
                    if np.linalg.norm(d)>0:
                        d/=np.linalg.norm(d); w=P[v]-ap; worst=max(worst,np.linalg.norm(w-np.dot(w,d)*d)/e)
            else: faces+=m
        print(n,rd,nm,'faces',faces,'worst edge shift/eps %.1f (facet width %.1f)'%(worst,4e-3*math.pi/n/e))
for n in(250,260,266,270,280): go(n,1e-7)
