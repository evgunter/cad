from trip_base import *
def bumped(s,p,by):
    """the STEP text with one of the two vertices' points at p moved by `by` in x"""
    ids=re.findall(r"(#\d+)\s*=\s*VERTEX_POINT\s*\(\s*'[^']*'\s*,\s*(#\d+)\s*\)",s); out=[]
    for v,q in ids:
        mm=re.search(re.escape(q)+r"\s*=\s*CARTESIAN_POINT\s*\(\s*'[^']*'\s*,\s*\(([^)]*)\)",s); c=[float(x) for x in mm[1].split(',')]
        out.append((v,q,c))
    return out
for psi,phi in((.3,.4),(1.2,4.0)):
    doc,b,t=half(psi,phi); o=doc.insert(Node.union([doc.output(t,1)])); ev=evaluate(doc); s=ev.step_string(o); vs=bumped(s,None,0)
    byp=collections.defaultdict(list); [byp[tuple(round(x,6) for x in c)].append((v,q,c)) for v,q,c in vs]
    two=[x for x in byp.values() if len(x)>1]; print(psi,phi,'vertices',len(vs),'at one place:',two)
    try: R=import_step(s); chk('STEP as written',R.body)
    except Exception as e: print('  REF',str(e)[:300])
    if two:
        (v1,q1,c1),(v2,q2,c2)=two[0][:2]
        for by in(1e-16,1e-12,1e-10):
            n=max(int(x) for x in re.findall(r'#(\d+)\s*=',s))+1
            line=f"#{n} = CARTESIAN_POINT('',({c2[0]+by*(1 if by>1e-15 else 0)!r},{c2[1]!r},{(c2[2] if by>1e-15 else 5e-17)!r}));\n"
            s2=re.sub(re.escape(v2)+r"(\s*=\s*VERTEX_POINT\s*\(\s*'[^']*'\s*,\s*)"+re.escape(q2),lambda m_:v2+m_[1]+f"#{n}",s); s2=s2.replace(f"{v2} ",line+f"{v2} ",1) if False else re.sub(r"(?m)^"+re.escape(v2)+r"\b",lambda m_:line+v2,s2,count=1)
            try: R=import_step(s2); chk(f'STEP, one of the two moved {by}',R.body)
            except Exception as e: print('  moved',by,'REF',str(e)[:300])
