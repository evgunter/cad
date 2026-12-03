import sys,re,collections,glob,os
sys.path.insert(0,os.path.dirname(__file__))
exec(open(os.path.join(os.path.dirname(__file__),'cls.py')).read().split("d=sys.argv[1]")[0])
def klass(s):
    surf,sh,kinds,oc,ang=s.split(':')
    a=ang[4:]; a=int(a) if a!='nan' else None
    k=kinds.split('+')
    if 'projected' in kinds or 'Nurbs' in kinds: return 'NURBS'
    if 'focal' in kinds: return 'CONE-'+sh
    if surf=='Plane' and sh.endswith('walls'): return 'S4'
    if sh.endswith('walls'): return f'{surf}-{sh}'
    if surf=='Cylinder' and kinds=='Ellipse/harm+Ellipse/harm' and oc=='oc=false' and a is not None and 80<=a<=100: return 'NODE-'+sh
    if sh=='both-shared': return 'S1'
    if sh=='one-shared': return 'S2'
    if sh=='vertex-alone': return 'S3'
    return '?'
def ex(rec):
    if rec is None: return 'nonote'
    site,depth=re.search(r'site=(\w+) depth=(\d+)',rec).groups()
    note=rec.split(' :: ',1)[1] if ' :: ' in rec else ''
    e=re.search(r'exit=(\S+)',note); e=e.group(1) if e else ''
    if site=='distance': return 'DIST@40'
    if site=='refuse':
        r=re.search(r' r=(\w+)',rec).group(1)
        if r!='Uncertified': return r
        return ('LENS2' if 'lens' in e else 'BOTHSTUCK')+f'@{depth}'
    return f'FLOOR:{e.split(":")[-1]}@{depth}'
for d in sys.argv[1:]:
  for f in sorted(glob.glob(d+'/*.log')):
    t=os.path.basename(f)[:-4]
    asks=parse(f); c=collections.Counter()
    for a in asks:
        if a[3]=='Embedded': c[(a[0],'E','')]+=1; continue
        if a[3]=='Crosses': c[(a[0],'C','')]+=1; continue
        k,p,shapes=exit_of(a[5])
        note=a[5].split(' :: ',1)[1] if a[5] and ' :: ' in a[5] else ''
        cx=re.search(r' cx=(.*?) cy=',note); cy=re.search(r' cy=(.*)$',note)
        kx=sorted(set(klass(s) for s in corner_shapes(cx.group(1) if cx else ''))) or ['pres']
        ky=sorted(set(klass(s) for s in corner_shapes(cy.group(1) if cy else ''))) or ['pres']
        c[(a[0],ex(a[5]),'/'.join(kx)+' x '+'/'.join(ky))]+=1
    print('==',t)
    for k,v in sorted(c.items()): print(f'   {v:4d} {k[0]:8s} {k[1]:22s} {k[2]}')
