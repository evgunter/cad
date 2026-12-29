from lib import *
from multi import cone,lean
k=math.tan(math.pi/8)
def rnd(x0,y0,x1,y1,r): return loop([(x0+r,y0),(x1-r,y0,k),(x1,y0+r),(x1,y1-r,k),(x1-r,y1),(x0+r,y1,k),(x0,y1-r),(x0,y0+r,k)])
def r1(x0,y0,x1,y1,r): return loop([(x0,y0),(x1,y0),(x1,y1-r,k),(x1-r,y1),(x0,y1)])
Q=lambda f,h=1:(lambda doc: ext(doc,h,*f()))
pairs={
 'plates alike, 4 round corners':(Q(lambda:[rnd(0,0,4,3,.5)]),Q(lambda:[rnd(0,0,4,3,.5)])),
 'round plate on square, same size':(Q(lambda:[rect(0,0,4,3)]),Q(lambda:[rnd(0,0,4,3,.5)])),
 'one corner round on square, flush sides':(Q(lambda:[rect(0,0,4,3)]),Q(lambda:[r1(0,0,4,3,.5)])),
 'one corner round, both':(Q(lambda:[r1(0,0,4,3,.5)]),Q(lambda:[r1(0,0,4,3,.5)])),
 'rounded .5 on .3':(Q(lambda:[r1(0,0,4,3,.5)]),Q(lambda:[r1(0,0,4,3,.3)])),
 'slot-shaped key across bar':(Q(lambda:[rect(0,0,4,1)]),Q(lambda:[loop([(1.5,-1),(2.5,-1,1),(2.5,2),(1.5,2)])])),
 'post half over edge':(Q(lambda:[rect(0,0,4,3)]),Q(lambda:[circ(4,1.5,.5)])),
 'post tangent inside edge':(Q(lambda:[rect(0,0,4,3)]),Q(lambda:[circ(3.5,1.5,.5)])),
 'post over corner':(Q(lambda:[rect(0,0,4,3)]),Q(lambda:[circ(4,3,.5)])),
 'disc on disc offset':(Q(lambda:[circ(1,1,1)]),Q(lambda:[circ(1.6,1,1)])),
 'disc on disc alike':(Q(lambda:[circ(1,1,1)]),Q(lambda:[circ(1,1,1)])),
 'counterbore: disc on small disc':(Q(lambda:[circ(1,1,.5)]),Q(lambda:[circ(1,1,1)])),
 'disc on disc inner tangent':(Q(lambda:[circ(1,1,1)]),Q(lambda:[circ(1.5,1,.5)])),
 'square inscribed on disc':(Q(lambda:[circ(1,1,1)]),Q(lambda:[rect(1-.5**.5,1-.5**.5,1+.5**.5,1+.5**.5)])),
 'slot on slot crossed':(Q(lambda:[loop([(0,1),(3,1,1),(3,2),(0,2,1)])]),Q(lambda:[loop([(1,0,1),(2,0),(2,3,1),(1,3)])])),
 'half disc on bar flush':(Q(lambda:[rect(0,0,4,1)]),Q(lambda:[loop([(1,0),(3,0,1)])])),
 'block over hole':(Q(lambda:[rect(0,0,4,3),circ(2,1.5,.5)]),Q(lambda:[rect(2,1,3.5,2)])),
 'plate w hole on plate, hole crossing edge':(Q(lambda:[rect(0,0,2,3)]),Q(lambda:[rect(1,0,4,3),circ(2,1.5,.5)])),
}
poses={'through seat':(rect(-2,-2,6,5),.5,1),'seat inside':(rect(-2,-2,6,5),-.5,3),'below seat':(rect(-2,-2,6,5),.25,.5),'above seat':(rect(-2,-2,6,5),1.25,.5),'part beside':(rect(-2,-2,1.9,1.2),.5,1)}
def run(op,pn,qn,dx=0):
    doc=Doc(); a,b=pairs[pn]; bl,z,h=poses[qn]
    na=a(doc); nb=b(doc)
    try:
        nbl=doc.insert(Node.extrude(prof(doc,bl),L(h*m)))
        sp=doc.space(nbl)
        pa=placed(doc,na,slid(0,0,-z),sp); pb=placed(doc,nb,slid(dx,0,1-z),sp)
        t=doc.assemble([pa,pb])
        n=doc.insert(Node.subtract(nbl,t) if op=='cut' else Node.union([nbl,t]))
        ev=evaluate(doc); v=ev.value(n).body()
        return 'built'
    except Exception as e:
        return (getattr(e,'inner_kind','')or type(e).__name__)+': '+str(e).split('refused: ')[-1][:160]
if __name__=='__main__':
    for op in ('cut','union'):
        for pn in pairs:
            for qn in poses: print(op,'|',pn,'|',qn,'|',run(op,pn,qn),flush=True)
