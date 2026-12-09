import re, sys, collections
# Per test: asks, Embedded, and each refusal's signature with its count.
def ptype(s):
    s = s.strip()
    m = re.match(r'(FaceKey\(\w+\)) (\w+) u\(([^)]*)\) v\(([^)]*)\) (.*)', s)
    if not m:
        return s[:60]
    face, kind, u, v, rest = m.groups()
    if rest.startswith('Err('):
        p = rest.split(')')[0] + ')'
        p = re.sub(r'VertexKey\(\w+\)', 'v', p)
    elif rest.startswith('Vacuous'):
        p = 'Vacuous'
    else:
        zs = re.findall(r'\] ?\[?x\([^)]*\) y\([^)]*\) (\w+)\(?([A-Z][a-z]+)?', '] ' + rest)
        zs = re.findall(r'y\([^)]*\) (\w+)(?:\((\w+)(?:, (\w+))?)?', rest)
        p = '+'.join(z[0] + (f'({z[1]}' + (f',{z[2]}' if z[2] and z[0] != 'Point' else '') + ')' if z[1] else '') for z in zs)
    vlo = float(v.split(',')[0]); vhi = float(v.split(',')[1])
    return f'{kind}:{p}'
tests = collections.OrderedDict()
cur = None
block = []
for line in open(sys.argv[1], errors='replace'):
    line = line.rstrip('\n')
    m = re.match(r'\s*START \[.*\] \(\s*\d+/\d+\) (\S+) (\S+)', line)
    if m:
        cur = m.group(2); tests[cur] = {'asks': 0, 'emb': 0, 'ref': collections.Counter(), 'ex': {}}
        continue
    if cur is None: continue
    t = tests[cur]
    me = re.match(r'\s*\[(\d+) Embedded asks\]', line)
    if me:
        t['asks'] += int(me.group(1)); t['emb'] += int(me.group(1)); block = []; continue
    if line.startswith('TMPREFUSE') or line.startswith('  '):
        block.append(line); continue
    if line.startswith('TMPGATE'):
        t['asks'] += 1
        if 'verdict=Embedded' in line:
            t['emb'] += 1; block = []; continue
        v = re.search(r'verdict=(\w+)\((\w+) \{ (.*?)\}\)', line)
        verdict = line.split('verdict=')[1].split(' d/r/s')[0] if 'verdict=' in line else '?'
        vk = re.sub(r'FaceKey\(\w+\)|EdgeKey\(\w+\)|VertexKey\(\w+\)', 'k', verdict)
        vk = re.sub(r'receipt=.*', '', vk)[:110]
        pres = [b for b in block if b.startswith('  PRES')]
        zl = [b for b in block if b.startswith('  ZL')]
        planes = [b for b in block if b.startswith('  PLANES')]
        sig = vk
        if pres:
            a, b = pres[-1][7:].split(' | ')
            b, nv = b.split(' ; ')
            near_v = 'near_v=[]' if 'near_v=[]' in nv else 'near_v=1+'
            sig += f' || {ptype(a)} | {ptype(b)} {near_v}'
        if zl:
            sig += ' || ZL ' + ','.join(sorted(set(z.split(':')[0][5:] for z in zl)))
        if planes:
            pl = planes[-1]
            n = re.search(r'n=(\d+)', pl).group(1)
            reads = re.findall(r'-> \((None|Some\((?:At|Clear)\((?:Positive|Negative))', pl)
            reads2 = re.findall(r'-> \(([^)]*?\)?\)?), ([^)]*\)?\)?)\)', pl)
            sr = re.findall(r'-> \((None|Some\(\w+\(\w+)[^,]*, (None|Some\(\w+\(\w+)', pl)
            sig += f' || planes n={n} ' + ';'.join(f'({x.replace("Some(","")},{y.replace("Some(","")})' for x, y in sr)
        t['ref'][sig] += 1
        t['ex'].setdefault(sig, line[:200] + '\n      ' + '\n      '.join(b[:400] for b in block))
        block = []
for name, t in tests.items():
    print(f'## {name}: asks {t["asks"]}, Embedded {t["emb"]}, refused {t["asks"] - t["emb"]}')
    for sig, c in t['ref'].most_common():
        print(f'   {c} x {sig}')
        if len(sys.argv) > 2:
            print('      ' + t['ex'][sig])
