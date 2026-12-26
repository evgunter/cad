import re,sys,math
src,dst,push,eps=sys.argv[1],sys.argv[2],float(sys.argv[3]),sys.argv[4]
L=open(src).read().split('\n')
nets=set()
for l in L:
    if 'B_SPLINE_CURVE_WITH_KNOTS' in l:
        i=l.index('(#')+1; nets|=set(x.strip() for x in l[i:l.index(')',i)].split(','))
o=[];n=0
for l in L:
    m=re.match(r'(#\d+) = CARTESIAN_POINT\(.*?\((.*)\)\);',l)
    if m and m[1] in nets:
        x,y,z=map(float,m[2].split(','))
        if math.hypot(x,y)<0.02:
            x+=push*math.copysign(1,x); n+=1
            l=f"{m[1]} = CARTESIAN_POINT('', ({x!r}, {y!r}, {z!r}));"
    if 'UNCERTAINTY_MEASURE' in l:
        l=re.sub(r'LENGTH_MEASURE\([^)]*\)',f'LENGTH_MEASURE({eps})',l)
    o.append(l)
open(dst,'w').write('\n'.join(o)); print(n)
