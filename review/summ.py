import re,sys,glob
for f in sys.argv[1:]:
    w=(0,'');a=(999,'');c=(0,'');n=0;bad=[]
    for l in open(f):
        if re.search('OVER|OPEN|WINDING|BOUNDS|REFUSED|NOT BUILT|panick',l): bad.append(l[:230].strip())
        m=re.search(r'screw ([\d.]+)δ fit ([\d.]+)δ corner (\S+) \| least ([\d.]+)',l)
        if not m: continue
        n+=1;k=l.split('| screw')[0]
        w=max(w,(max(float(m[1]),float(m[2])),k));c=max(c,(float(m[3]),k));a=min(a,(float(m[4]),k))
    print('==',f,n,'worst',w,'corner',c[0],'angle',a); [print('   ',b) for b in bad]
