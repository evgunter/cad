import sys,re,collections
def table(path):
    rows=collections.defaultdict(lambda: collections.Counter())
    pend=None
    for line in open(path):
        if line.startswith('CERT'):
            pend=line.split()[1]
        elif line.startswith('SSC'):
            f=line.split()
            if f[1]+' '+f[2]!='FaceKey(1v3) FaceKey(3v3)':
                break
            d=int(f[3][2:])
            if 'Certified' in line:
                rows[d]['cert-'+(pend or '?')]+=1
            else:
                rows[d]['split']+=1
            pend=None
    return rows
t={k:table(f'/home/user/ssc-{k}.log') for k in ['old','new','fix']}
print('| depth | cell width (rad, u x v) | e284fe3ab9: split / carrier / plane | main: split / carrier / plane | fix: split / carrier / plane |')
print('|---|---|---|---|---|')
for d in range(0,14):
    cells=[]
    for k in ['old','new','fix']:
        r=t[k][d]; cells.append(f"{r['split']} / {r['cert-carrier']} / {r['cert-planes/graph']}")
    print(f'| {d} | | '+' | '.join(cells)+' |')
for k in ['old','new','fix']:
    tot=collections.Counter()
    for r in t[k].values(): tot+=r
    print(k,dict(tot))
