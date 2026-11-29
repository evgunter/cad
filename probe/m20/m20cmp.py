import sys,re,collections
sys.path.insert(0,'/root/.local/share/cad-work/boxfinish-m4')
from m20 import load,kind,drive,K
def box(sp): return tuple((float(a),float(b)) for a,b in re.findall(r'=\[([^,]+),([^\]]+)\]',sp))
def inside(a,b): return all(bl<=al and ah<=bh for (al,ah),(bl,bh) in zip(a,b))
def summ(R):
    fin=collections.defaultdict(lambda:[0,0.0])
    for dr,fs in R['final'].items():
        for f in fs:
            k=f['cls']+('/'+re.split(r'[ {]',f['detail'])[0] if f['cls']=='Budget' else '')
            fin[k][0]+=1; fin[k][1]+=f['vol']
    lv={c:v for c,v in R['leaf'].items() if kind(c)=='leaf'}
    return fin,sum(v['ms'] for v in lv.values())/1e3,len(lv),collections.Counter(v['verdict'].split(' ')[0] for v in lv.values())
base,sw=sys.argv[1],sys.argv[2]
A=load(base);B=load(sw)
fa,ta,na,va=summ(A); fb,tb,nb,vb=summ(B)
print(base,'->',sw,'| drives',len(A['final']),len(B['final']),'| leaves replayed',na,nb,'| leaf time s %.0f %.0f'%(ta,tb),'| replay verdicts',dict(va),dict(vb))
for k in sorted(set(fa)|set(fb)): print('  final %-22s n %6d -> %6d   volume %10.4f -> %10.4f'%(k,fa[k][0],fb[k][0],fa[k][1],fb[k][1]))
print('  zero-width replay',collections.Counter(v.split(' at ')[0] for v in A['zero'].values()),collections.Counter(v.split(' at ')[0] for v in B['zero'].values()))
# rows held per baseline leaf
pred2row={}
for R in (A,B):
    for ds in R['doors'].values():
        for d in ds:
            for n in re.findall(r'"(\w+)"',d['names']): pred2row[n]=d['row']
la={(drive(c),v['spans']):(c,v) for c,v in A['leaf'].items() if kind(c)=='leaf'}
lb={(drive(c),v['spans']):(c,v) for c,v in B['leaf'].items() if kind(c)=='leaf'}
diff=collections.Counter(); ex=collections.defaultdict(list)
for k,(c,v) in la.items():
    if k not in lb: continue
    c2,v2=lb[k]; x=v['verdict'].split(' ')[0]+('' if not v['verdict'].startswith('REFUSED') else ' '+v['verdict'].split(' ')[1]); y=v2['verdict'].split(' ')[0]+('' if not v2['verdict'].startswith('REFUSED') else ' '+v2['verdict'].split(' ')[1])
    if x!=y:
        m=re.search(r'predicate: Some\("(\w+)"\)',v2['first']); p=m.group(1) if m else '-'
        rows=','.join(sorted({d['row'] for d in B['doors'].get(c2,[])})) or '-'
        key=(x,y,pred2row.get(p,'?')+':'+p if p!='-' else 'rows held '+rows); diff[key]+=1
        if len(ex[key])<2: ex[key].append(k[0]+' '+k[1][:60])
print('  leaves on the same box whose verdict differs:',sum(diff.values()),'of',sum(1 for k in la if k in lb),'boxes in both')
for k,n in diff.most_common(): print('    %5d  %s -> %s  first escalation at the deciding node: %s   e.g. %s'%(n,k[0],k[1],k[2],ex[k][0]))
# baseline certified boxes: what becomes of them
fate=collections.defaultdict(lambda:collections.Counter()); n=0; drivesbud=collections.Counter()
for dr,fs in A['final'].items():
    fb_=[(box(f['spans']),f) for f in B['final'].get(dr,[])]
    for f in fs:
        if f['cls']!='Certified': continue
        bx=box(f['spans']); c=la.get((dr,f['spans']),(None,))[0]
        rows=tuple(sorted({d['row'] for d in A['doors'].get(c,[])})) if c else ('?',)
        whole=[g for (b2,g) in fb_ if b2==bx]
        cls=collections.Counter()
        for b2,g in fb_:
            fr=1.0
            for (al,ah),(bl,bh) in zip(bx,b2):
                if bh>bl: fr*=max(0.0,min(ah,bh)-max(al,bl))/(bh-bl)
                elif not (al<=bl<=ah): fr=0.0
            if fr>0: cls[g['cls']]+=g['vol']*fr
        tot=sum(cls.values())
        if whole and whole[0]['cls']=='Certified': out='same leaf certified'
        elif tot<f['vol']*0.5: out='not found (the drive ended otherwise)'
        elif cls['Certified']>=tot*0.999999: out='certified again, in other boxes'
        elif cls['Certified']>0: out='partly certified, rest '+'+'.join(sorted(k for k in cls if k!='Certified' and cls[k]>tot*1e-9))
        else: out='none certified: '+'+'.join(sorted(k for k in cls if cls[k]>tot*1e-9))
        fate[rows or ('none held',)][out]+=1
        fate[rows or ('none held',)]['~vol base']+=f['vol']; fate[rows or ('none held',)]['~vol certified after']+=cls['Certified']
print("  today's certified leaves, by rows held today -> under the switch:")
for rows,c in sorted(fate.items()): print('    ',rows,{k:(round(v,4) if k.startswith('~') else v) for k,v in sorted(c.items())})
# members
mem=[0,0,0]
for (dr,sp),(eq,df) in B['member'].items(): mem[0]+=1; mem[1]+=eq; mem[2]+=df
newc=[(dr,sp) for (dr,sp) in B['member'] if not any(f['spans']==sp and f['cls']=='Certified' for f in A['final'].get(dr,[]))]
nm=[sum(B['member'][k][0] for k in newc),sum(B['member'][k][1] for k in newc)]
print('  members under the switch: certified leaves',mem[0],'replays equal',mem[1],'differ',mem[2],'| newly certified boxes',len(newc),'equal',nm[0],'differ',nm[1])
print('  parted:',len(A['parted']),len(B['parted']),'with a note before:',sum(1 for v in B['parted'].values() if v[1]))
