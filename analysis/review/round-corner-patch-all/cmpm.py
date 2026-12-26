import sys,hashlib,pickle; from rp import *
from words import sel
SH={'square':[(0,0,0),(2,0,0),(2,2,0),(0,2,0)],'ell':[(0,0,0),(2,0,0),(2,1,0),(1,1,0),(1,2,0),(0,2,0)],'half':[(1,0,1.0),(-1,0,0)],'arch':[(0,0,0),(2,0,0),(2,2,.5),(0,2,0)],'D':[(-1,-1,0),(0,-1,1.0,'t'),(0,1,0,'t'),(-1,1,0)]}
out={}
for k,V in SH.items():
    n=len(V); S=carriers(V); R=random.Random(5)
    for t in range(9):
        doc=Doc(); b=doc.insert(Node.extrude(prof(doc,V),L(1.0))); ev=evaluate(doc); al=list(ev.all_edges(b)); E,_=edges(ev,b,dict(V=V))
        want=[('side',i) for i in range(n)]; ups=[('up',i) for i in range(n) if ('up',i) in E]
        if t==0: w=want
        elif t<=len(ups) and t<5: w=want+[ups[t-1]]
        elif t==5: w=ups
        elif t==6: w=want+ups
        else: w=[q for q in want+ups if R.random()<.6]
        w=w or want[:1]
        for kind in('fillet','chamfer'):
            nd=doc.insert(getattr(Node,kind)(b,L(.12),[al[E[q]] for q in w])); ev=evaluate(doc)
            try: O=ev.value(nd).body(); O.validate_geometric()
            except Exception as e: out[(k,t,kind)]=('REF',re.sub(r'(refused )?at .*?: ','',str(e))[:120]); continue
            nm=[str(x) for f in(ev.all_faces,ev.all_edges,ev.all_vertices) for x in f(nd)]
            try: st=hashlib.md5(re.sub(r"\d{4}-\d\d-\d\dT[\d:]*","",ev.step_string(nd)).encode()).hexdigest()
            except Exception as e: st='step '+str(e)[:40]
            out[(k,t,kind)]=('OK',vol(O),nm,st)
pickle.dump(out,open(sys.argv[1],'wb'))
