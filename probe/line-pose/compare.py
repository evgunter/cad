import sys,collections
C=collections.Counter
def load(p):
    r={}
    for l in open(p):
        parts=[x.strip('\n') for x in l.split(' | ')]
        h=parts[0].split(' ')
        lanes=[]
        for q in parts[1:]:
            f=q.split(' ')  # kind clean said xk xclean xsaid
            lanes.append(tuple(f))
        r[int(h[0])]=(h,lanes)
    return r
H=load(sys.argv[1]); 
names=['f64','point','box','member']
K=C(); bad=C(); ex={}
def note(k,i):
    bad[k]+=1; ex.setdefault(k,[]).append(i)
for i,(h,L) in H.items():
    eps,k,far=float(h[1]),float(h[2]),float(h[3]); a,b=float(h[5]),float(h[6])
    tol=0.02 if eps<1e-11 else 1e-3
    for n,l in zip(names,L):
        K[(n,l[0])]+=1
        if 'FAULT' in l[0] or 'FAULT' in l[3]: note((n,'fault',l[0],l[3]),i)
        if n in('f64','point') and abs(far)<=1e3:
            if l[0]=='Apart' and not (a*b>0 and min(abs(a),abs(b))>=k-tol*k): note((n,'apart-untrue'),i)
            if l[0]=='Lies' and max(abs(a),abs(b))>1+tol: note((n,'lies-untrue'),i)
            if l[3]=='Meets' and not (a*b>0 and min(abs(a),abs(b))>1): note((n,'nomeet-untrue'),i)
            if ':in' in l[3] and not l[3].startswith('Err') and a*b>0: note((n,'cross-untrue'),i)
    if L[0][0]!=L[1][0]: note(('f64-vs-point',L[0][0],L[1][0]),i)
    bx,m=L[2],L[3]
    if bx[1]=='1' and m[1]=='1':
        K['posepairs']+=1
        if bx[2]!=m[2]: note(('pose record parts',bx[0],m[0]),i)
        elif (bx[0]=='Lies')!=(m[0]=='Lies'): note(('POSE EQUAL RECORD DIFF ANSWER',bx[0],m[0]),i)
        elif bx[0]!=m[0]: note(('pose class only',bx[0],m[0]),i)
    if bx[4]=='1' and m[4]=='1':
        K['crosspairs']+=1
        if bx[5]!=m[5]: note(('cross record parts',bx[3],m[3]),i)
        elif bx[3]!=m[3]: note(('CROSS EQUAL RECORD DIFF ANSWER',bx[3],m[3]),i)
print(len(H)); 
for k,v in sorted(K.items(),key=str): print(k,v)
print('--- notes')
for k,v in sorted(bad.items(),key=str): print(k,v,ex[k][:3])
if len(sys.argv)>2:
    B=load(sys.argv[2]); D=C(); dx={}
    for i,(h,L) in H.items():
        if B[i][0]!=h: print('input differs',i); break
        for n,l,o in zip(names,L,B[i][1]):
            for w,x in(('pose',0),('cross',3)):
                if l[x]!=o[x] or l[x+1]!=o[x+1]:
                    kk=(n,w,o[x],o[x+1],'->',l[x],l[x+1]); D[kk]+=1; dx.setdefault(kk,[]).append(i)
    print('=== base -> head')
    for k,v in sorted(D.items(),key=lambda t:(t[0][0],t[0][1],-t[1])): print(v,*k,dx[k][:2])
