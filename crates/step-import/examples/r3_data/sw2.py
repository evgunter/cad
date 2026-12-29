import re,math
want=set(re.match(r'\S+',l)[0] for f in("curved1","curved2","curved3","curved3e12") for l in open(f+".out") if re.search(r'rimpts: bad=[1-9]',l))
print('#',len(want),want)
for f in ("curved1","curved2","curved3"):
  for l in open(f+".txt"):
    n=l.split(' ;')[0]
    if n not in want: continue
    head,hol=l.split('= '); t=float(l.split(';')[1]); p=[float(x) for x in l.split(';')[2].split(',')]
    turn=[tuple(map(float,x.split(','))) for x in head.split(';')[3].split()[2:]]
    H=hol.strip().split(' ; '); (r0,y0),(r1,y1)=turn[3],turn[4]; m=(r1-r0)/(y1-y0); k=t*math.sqrt(1+m*m); q=H[0].split()
    c=[i for i,a in enumerate(q) if ',' in a and abs(float(a.split(',')[0])-(r0+m*(float(a.split(',')[1])-y0)))<2e-3 and y0-t-1e-3<=float(a.split(',')[1])<=y1+t+1e-3]
    assert len(c)==2,(n,c,q)
    for i in c: a=[float(x) for x in q[i].split(',')]; q[i]=f"{a[0]-k},{a[1]}"
    H[0]=' '.join(q); hit=0
    for i,o in enumerate(H):
      if o.startswith('-box@y'):
        w=o.split(); a=math.radians(float(w[0].split(',')[1])); z=p[2]*math.cos(a)+p[0]*math.sin(a); half=float(w[-1])-t
        if abs(z)<half and float(w[3])+t<p[1]<float(w[4])-t:
          hit+=1
          if z>0: w[-1]=str(half)
          else: w[-2]=str(-half)
          H[i]=' '.join(w)
    print('#',n,'slots over the pick',hit); print(head+'= '+' ; '.join(H))
