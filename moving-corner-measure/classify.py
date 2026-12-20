import re,sys,collections
rows=collections.OrderedDict()
for line in open(sys.argv[1]):
    tag,_,rest=line.rstrip('\n').partition('\t')
    r=rows.setdefault(tag,{})
    if rest.startswith('NOTCH') or rest.startswith('SLOT'):
        m=re.search(r': (EMBEDDED|Refused\(Budget \{ stop: (\w+)[^}]*\}?[^)]*?a: FaceKey\((\w+)\), b: FaceKey\((\w+)\))', rest)
        r['verdict']= 'EMBEDDED' if 'EMBEDDED' in rest else (f"{m.group(2)} {m.group(3)}/{m.group(4)}" if m else rest[:80])
        r['time']=re.search(r'\(([\d.]+m?s)\)\s*$',rest).group(1)
    elif rest.startswith('RECEIPT'):
        r['splits']=re.search(r'splits: (\d+)',rest).group(1)
    elif rest.startswith('COUNTS'):
        body=rest[len('COUNTS '):].split('\tLAST:')[0]
        c=collections.Counter()
        for kv in body.split('; '):
            if '=' not in kv: continue
            k,_,n=kv.rpartition('=')
            try: n=int(n)
            except: continue
            if k.startswith('NS ') or k.startswith('LOCAL'): cl='i'
            elif 'rates do not part' in k or 'departs' in k: cl='ii'
            elif k.startswith('RUNSTOP'): cl='iii'
            elif 'zero_on' in k or 'banded=true' in k: cl='iv'
            elif k.startswith('signPt') and 'held=true' in k and 'nonzero' in k: cl='v:order0'
            elif k.startswith('signPt') and 'held=false' in k: cl='v:notheld'
            elif k.startswith('signNone'): cl='v:centred'
            elif k.startswith('WIM'): cl='v:wimcap'
            elif k.startswith('sep') or k.startswith('dep'): continue
            else: cl='v:'+k[:30]
            c[cl]+=n
        r['classes']=c
        dep=collections.Counter()
        for kv in body.split('; '):
            k,_,n=kv.rpartition('=')
            m=re.match(r'dep[AB] FaceKey\((\w+)\)/FaceKey\((\w+)\)',k)
            if m:
                try: dep[f"{m.group(1)}/{m.group(2)}"]+=int(n)
                except: pass
        r['dep']=dep.most_common(2)
print("| ask | verdict | splits | time | (i) local/straddle | (ii) rates/departs | (iii) RunCuts | (iv) Zero::Side | (v) other | top split pairs |")
print("|---|---|---|---|---|---|---|---|---|---|")
for tag,r in rows.items():
    c=r.get('classes',collections.Counter())
    other=", ".join(f"{k[2:]} {v}" for k,v in sorted(c.items()) if k.startswith('v:'))
    print(f"| {tag} | {r.get('verdict','?')} | {r.get('splits','?')} | {r.get('time','?')} | {c.get('i',0)} | {c.get('ii',0)} | {c.get('iii',0)} | {c.get('iv',0)} | {other} | {', '.join(f'{p} {n}' for p,n in r.get('dep',[]))} |")
