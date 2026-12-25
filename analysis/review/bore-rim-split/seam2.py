from sp import *
def at_t(ph,n=2,phi=.4,psi=.3,e=0.0):
    doc=Doc(); b=PARTS['bore'][0](doc,n,ph); t=doc.insert(Node.split(b,knife(doc,b,(0,0),1-e,0,psi,phi))); ev=evaluate(doc); r=[]
    for k in(0,1):
        o=doc.output(t,k); q=[]
        for v in ev.all_vertices(o):
            try: p=[float(c.meters) for c in ev.vertex_position(o,v)]
            except Exception: q.append('TIED'); continue
            if max(abs(a-b) for a,b in zip(p,(math.cos(phi),math.sin(phi),0)))<(1e-7 if not e else .5): q.append(re.sub(r'"\d+:[0-9a-f]+"','#',str(v)))
        r.append(sorted(q))
    return r
A=at_t(1.4)
for ph in(1.0,2.5,.6,3.3): print('seam',ph,at_t(ph)==A,[len(x) for x in at_t(ph)])
print('three arcs',[len(x) for x in at_t(1.0,3)],'closed circle',[len(x) for x in at_t(0,None)])
