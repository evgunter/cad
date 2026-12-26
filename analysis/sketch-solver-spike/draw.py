import sys,math
from PIL import Image,ImageDraw
T={'rrect':([(0,1),(2,3),(4,5),(6,7)],[(8,1,2),(9,3,4),(10,5,6),(11,7,0)]),
'slot':([(2,3),(4,5)],[(0,2,4),(1,3,5)]),
'chain':([(0,1),(2,4),(6,7)],[(3,1,2),(5,4,6)]),
'bracket':([(0,1),(1,2),(2,3),(4,5),(5,6),(6,0)],[(7,3,4)]),
'arm':([(0,1),(1,2)],[]),'ssa':([(0,1),(0,2),(1,2)],[]),'quad':([(0,1),(1,2),(2,3),(3,0)],[]),
'jog':([(0,1),(3,4),(6,7)],[(2,1,3),(5,4,6)])}
# jog's points in order: p0 p1 c1 p2 p3 c2 p4 p5
kind=sys.argv[1]; rows=[]
for f in sys.argv[3:]:
    rows.append([(l.split()[1],[float(v) for v in l.split()[2:]]) for l in open(f) if l.startswith('PTS')])
W=330; im=Image.new('RGB',(W*4,W*len(rows)),'white'); d=ImageDraw.Draw(im)
for r,row in enumerate(rows):
    pts=[v for n,x in row for v in [x]]
    n=len(T[kind][0]); m=(16 if kind=='bracket' else 10**9)
    xs=[v for x in pts for v in x[:m:2]]; ys=[v for x in pts for v in x[1:m:2]]
    s=(W-50)/max(max(xs)-min(xs),max(ys)-min(ys)); x0,y0=min(xs),min(ys)
    for c,(name,x) in enumerate(row):
        P=lambda i:(c*W+25+(x[2*i]-x0)*s, r*W+W-25-(x[2*i+1]-y0)*s)
        for a,b in T[kind][0]: d.line([P(a),P(b)],fill='black',width=3)
        for k,a,b in T[kind][1]:
            C=P(k);A=P(a);B=P(b)
            ta=math.atan2(A[1]-C[1],A[0]-C[0]);tb=math.atan2(B[1]-C[1],B[0]-C[0])
            dt=(tb-ta+math.pi)%(2*math.pi)-math.pi; ra=math.dist(A,C);rb=math.dist(B,C)
            q=[(C[0]+(ra+(rb-ra)*i/20)*math.cos(ta+dt*i/20),C[1]+(ra+(rb-ra)*i/20)*math.sin(ta+dt*i/20)) for i in range(21)]
            d.line(q,fill='red',width=3); d.ellipse([C[0]-2,C[1]-2,C[0]+2,C[1]+2],fill='blue')
        d.text((c*W+5,r*W+5),name,fill='blue')
        d.rectangle([c*W,r*W,c*W+W-1,r*W+W-1],outline='gray')
im.save(sys.argv[2])
