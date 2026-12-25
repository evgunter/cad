import sys; from importlib.machinery import SourceFileLoader
sys.argv0=sys.argv; name,tree,orc,shape=sys.argv[1:5]
src=open(__import__('os').path.join(__import__('os').path.dirname(__import__('os').path.abspath(__file__)),'cmp.py')).read().split("b,h=")[0]; exec(src)
h=rd(f's/{name}.{tree}.out')[shape]; O=ro(orc)[shape] if orc!='-' else None
seen={}
for o,t in h.items(): seen.setdefault(tuple(t),[]).append(o)
ref=set(O) if O else set(next(iter(seen)))
for t,os in seen.items():
    print(len(os),os[:3]); T={x.replace(' TIE','') for x in t}
    for x in sorted(ref-T): print('   want',x)
    for x in sorted(T-ref): print('   got ',x)
