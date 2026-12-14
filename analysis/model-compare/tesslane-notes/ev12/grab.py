import json,html,sys
p='/root/.claude/projects/-home-user-cad/b8c34796-b049-500f-a1b1-501f0fcd1db9.jsonl'
K1,K2,out=sys.argv[1],sys.argv[2],sys.argv[3]
best=None
for line in open(p,errors='replace'):
    if K1 not in line: continue
    try: o=json.loads(line)
    except Exception: continue
    def walk(x):
        if isinstance(x,str):
            if K1 in x and K2 in x and 'cross-session-message from-session' in x and 'grab.py' not in x: yield x
        elif isinstance(x,dict):
            for v in x.values(): yield from walk(v)
        elif isinstance(x,list):
            for v in x: yield from walk(v)
    for s in walk(o):
        if best is None or len(s)<len(best): best=s
i=best.index(K1); j=best.index('</cross-session-message>',i)
txt=html.unescape('\n'.join(l[4:] if l.startswith('    ') else l for l in best[i:j].split('\n'))).strip()
open(out,'w').write(txt+'\n'); print(out,len(txt))
