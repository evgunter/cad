from sp import *
from tool import half_block
def S(v):
    s=str(v); r=re.findall(r'"sense":("?\w+"?|\{.*?\}\}?)',s); k='CrossingVertex' if 'CrossingVertex' in s[:260] else 'Crossing' if '"Crossing"' in s[:200] else 'EdgeCrossing' if 'EdgeCrossing' in s[:200] else s[:120]
    e='through' if '"Through"' in s else ''
    return k,r[-1][:40] if r else '',e
def at_touch(ev,o,p):
    out=[]
    for v in ev.all_vertices(o):
        res=ev.resolve(o,v) if not hasattr(o,'x') else None
        try: q=[float(c.meters) for c in ev.vertex_position(o,v)]
        except Exception as e: out.append((S(v),str(e)[:60])); continue
        if max(abs(a-c) for a,c in zip(p,q))<1e-7: out.append((S(v),'one'))
    return out
for part in('bore','cbore','blind','boss-','boss+','rod'):
    f,r,z=PARTS[part]; psi,phi=.3,.4; p=(r*math.cos(phi),r*math.sin(phi),z)
    doc=Doc(); b=f(doc,2,1.4); t=doc.insert(Node.split(b,knife(doc,b,(0,0),r,z,psi,phi))); 
    A=doc.insert(Node.subtract(b,half_block(doc,b,(0,0),r,z,psi,phi,1))); B=doc.insert(Node.subtract(b,half_block(doc,b,(0,0),r,z,psi,phi,-1)))
    ev=evaluate(doc)
    print(part); print('  split below',at_touch(ev,doc.output(t,1),p)); 
    try: print('  minus the block above',at_touch(ev,A,p))
    except Exception as e: print('  ',str(e)[:200])
    print('  split above',at_touch(ev,doc.output(t,0),p))
    try: print('  minus the block below',at_touch(ev,B,p))
    except Exception as e: print('  ',str(e)[:200])
