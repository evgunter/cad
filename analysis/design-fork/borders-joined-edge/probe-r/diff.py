# per shape & reader, print only parent lines that differ between tables; and ends per table
import sys,collections; sys.argv=[sys.argv[0]]+sys.argv[1:]
import io,contextlib
with contextlib.redirect_stdout(io.StringIO()): exec(open(__file__.replace('diff.py','tab.py')).read())
def sh(q): 
    import re
    return re.sub(r', 0\.0\]','',q.replace('"','')).replace('-0.0','0.0')
for n,rs in by.items():
    for k,g in (('obs',1),('rep',2),('raw',3)):
        t=collections.OrderedDict()
        for r in rs:
            parts=[]
            for l in r[2]:
                m=re.match(r'RR obs=(.*) rep=(.*) raw=(.*)$',l); parts.append(norm(m[g],r[1]))
            t.setdefault(tuple(sorted(parts)),[]).append(r)
        common=set.intersection(*[set(p) for p in t]) if t else set()
        print(f'== {n} {k} {[len(x) for x in t.values()]}')
        for p,o in t.items():
            e=collections.Counter(re.sub(r'.*(Emission|Escalated|^ok).*',r'\1',r[3]) for r in o)
            print('   --',len(o),dict(e),'e.g.',' '.join(r[1] for r in o[:4]))
            for q in p:
                if q not in common: print('       ',sh(q)[:700])
