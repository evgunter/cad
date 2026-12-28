import re,sys,math
# for each pose main answers and head refuses: the hinge's corner, its two edges by length, rise in eps, bearing off the plane's line
for n in '012':
    m={l.split(' ')[0]:l for l in open(f'flat-main-{n}.txt')}; h={l.split(' ')[0]:l for l in open(f'flat-head-{n}.txt')}
    for i in m:
        if '|' in m[i] and '|' in h.get(i,'') and 'ok right' in m[i] and '| err' in h[i]:
            p=eval(re.search(r'\[.*\]',m[i]).group()); v=int(re.search(r' v(\d+) ',m[i]).group(1)); d=float(re.search(r'dir ([\d.]+)',m[i]).group(1)); k=float(re.search(r' k ([\d.]+)',m[i]).group(1))
            out=[]
            for j in range(len(p)):
                f=lambda q:k*(math.cos(d)*(q[0]-p[v][0])+math.sin(d)*(q[1]-p[v][1]))
                e=[p[(j+1)%len(p)],p[j-1]]
                s=[(round(math.dist(q,p[j]),2),round(f(q),2),round(math.degrees(math.atan2(q[1]-p[j][1],q[0]-p[j][0])-(d-math.pi/2))%360)) for q in e]
                if abs(f(p[j]))<1: out.append((j,round(f(p[j]),2),s,'wide',(s[1][2]-s[0][2])%360))
            print(i,'k',k,h[i].split('|')[1].strip(),out)
