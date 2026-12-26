import re,sys,math
src,dst,push,eps=sys.argv[1],sys.argv[2],float(sys.argv[3]),sys.argv[4]
o=[];n=0
for l in open(src).read().split('\n'):
    m=re.match(r'(#9\d{5}) = CARTESIAN_POINT\(.*?\((.*)\)\);',l)
    if m:
        x,y,z=map(float,m[2].split(','))
        if z>0.4999:
            y+=push*math.copysign(1,y); n+=1
            l=f"{m[1]} = CARTESIAN_POINT('', ({x!r}, {y!r}, {z!r}));"
    if 'UNCERTAINTY_MEASURE' in l:
        l=re.sub(r'LENGTH_MEASURE\([^)]*\)',f'LENGTH_MEASURE({eps})',l)
    o.append(l)
open(dst,'w').write('\n'.join(o)); print(n)
