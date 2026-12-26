import os,sys
D=__import__('os').environ['D']+'/'; n=dj=nar=wid=same=cl=0; w=[]
for f in os.listdir(D+'PH'):
    if not os.path.exists(D+'PB/'+f): continue
    r=lambda p:{int(l.split()[0]):tuple(float(v) for v in l.split()[1:]) for l in open(D+p+'/'+f) if len(l.split())==4}
    H,B=r('PH'),r('PB')
    for k in H.keys()&B.keys():
        h,b=H[k],B[k]; n+=1
        if h[0]!=b[0]: cl+=1; continue
        if h[1]>b[2] or b[1]>h[2]: dj+=1; w.append((f,k,h,b))
        same+=h==b; nar+=h[2]-h[1]<.99*(b[2]-b[1]); 
        if h[2]-h[1]>1.05*(b[2]-b[1]): wid+=1
print(n,'volumes; closed part differs',cl,'; quadrature part: disjoint',dj,'same',same,'narrower',nar,'wider',wid); print(w[:5])
