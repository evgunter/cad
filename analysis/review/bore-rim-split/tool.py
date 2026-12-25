from sp import *
def half_block(doc,body,c,r,z,psi,phi,side):
    sp,cp,sf,cf=math.sin(psi),math.cos(psi),math.sin(phi),math.cos(phi)
    fr=placing.axes_at((c[0]+r*cf,c[1]+r*sf,z),(-sf,cf,0),(-sp*cf,-sp*sf,cp))
    b=box(doc,9,9,9*side); return doc.place(b,doc.space(body),Placed.unmated(placing.moves(doc,fr)))
def words(ev,o,p,tol=1e-7):
    r=[]
    for v in ev.all_vertices(o):
        q=[float(c.meters) for c in ev.vertex_position(o,v)] if True else 0
        if max(abs(a-b) for a,b in zip(p,q))<tol: r.append(v)
    return r
if __name__=='__main__':
    for part in('bore','boss-','boss+','rod'):
        for op in('sub','int'):
            for side in(1,-1):
                f,r,z=PARTS[part]; doc=Doc(); b=f(doc,2,.4+1); psi,phi=.3,.4
                t=half_block(doc,b,(0,0),r,z,psi,phi,side)
                n=doc.insert(Node.subtract(b,t) if op=='sub' else Node.intersect([b,t])); ev=evaluate(doc)
                p=(r*math.cos(phi),r*math.sin(phi),z)
                try: B=ev.value(n).body(); B.validate()
                except Exception as e: print(part,op,side,'REF',str(e)[:260]); continue
                vs=[]
                for v in ev.all_vertices(n):
                    try: q=[float(c.meters) for c in ev.vertex_position(n,v)]
                    except Exception as e: q=None; vs.append(('tied?',str(e)[:80],str(v)[-300:])); continue
                    if max(abs(a-c) for a,c in zip(p,q))<1e-7: vs.append(str(v))
                print(part,op,side,'at the touch:',len(vs)); [print('    ',re.sub(r'"?(digest|ordinal)"?: ?"?\w+"?,? ?','',str(v))[-420:]) for v in vs]
