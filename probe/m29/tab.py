import sys,re,collections
C=['point','rounding','PARAM','opaque','noexpr','nosession']
def group(site):
    s=site
    if 'props.rs:L6' in s: return 'L6 topo deciding_walk volume'
    if 'props.rs:L7' in s: return 'L7 topo quadrature contribution'
    if 'topo/src/props/quad_lane' in s or re.match(r'topo/src/props.rs:',s): return 'L1 topo quad lane'
    if 'topo/src/loop_winding' in s: return 'L2 topo loop winding'
    if 'topo/src/clearance.rs' in s: return 'L3 topo clearance engine'
    if 'topo/src/injective.rs' in s: return 'L4 topo injective'
    if 'topo/src/cell_region.rs' in s: return 'L5 topo cell region'
    if 'intersect/section_bounds' in s: return 'G1 geom-brep section_bounds'
    if 'geom-brep/src/ssi/' in s: return 'G2 geom-brep ssi'
    if 'carrier_net' in s: return 'G3 geom-brep carrier_net'
    if 'spline_face' in s: return 'G4 geom-brep spline_face'
    if 'pcurve_cache' in s: return 'G5 geom-brep pcurve_cache'
    if 'wire.rs' in s: return 'W editor-core clearance bounds'
    if s.startswith('geom-brep'): return 'Gx geom-brep other: '+s.split(':')[0].replace('geom-brep/src/','')
    if s.startswith('topo'): return 'Lx topo other: '+s.split(':')[0].replace('topo/src/','')
    return 'other: '+s.split(':')[0]
def parse(fn):
    leaves=[];members=collections.defaultdict(list);drives=[]
    for l in open(fn,errors='replace'):
        p=l.rstrip('\n').split('\t')
        if p[0]=='LEAF':
            d=dict(label=p[1],box=p[2],ms=float(p[3]),verdict=p[4])
            for f in p[5:]:
                k,_,v=f.partition(':'); d[k]=v
            leaves.append(d)
        elif p[0]=='MEMBER':
            d=dict(label=p[1],box=p[2],m=p[3],at=p[4],builds=p[5])
            for f in p[6:]:
                k,_,v=f.partition(':'); d[k]=v
            members[(p[1],p[2])].append(d)
        elif p[0]=='MEMBERS': members[(p[1],p[2])].append(dict(skipped=True))
        elif p[0]=='DRIVE': drives.append(p)
    return leaves,members,drives
def xs(s):
    out={}
    for e in filter(None,(s or '').split(';')):
        site,_,v=e.rpartition('=')
        out[site]=list(map(int,v.split('/')))
    return out
def us(s):
    out={}
    for e in filter(None,(s or '').split(';')):
        k,_,v=e.rpartition('='); n,_,kind=k.rpartition('@'); out[(n,kind)]=int(v)
    return out
def vk(v): return v.split()[0]
fn=sys.argv[1]; leaves,members,drives=parse(fn)
print('== file',fn,': drives',len(drives),', leaves',len(leaves))
agg=collections.defaultdict(lambda:[0]*6); lw=collections.defaultdict(collections.Counter); sites=collections.defaultdict(set)
for L in leaves:
    seen=set()
    for site,v in xs(L.get('X')).items():
        g=group(site); sites[g].add(site)
        for i in range(6): agg[g][i]+=v[i]
        if v[2]>0: seen.add(g)
    for g in seen: lw[g][vk(L['verdict'])]+=1
print('\n-- part 1: crossings per lift (leaf replays; classes point/rounding/PARAM/opaque/noexpr/nosession), leaves crossing at PARAM width by verdict')
for g in sorted(agg):
    v=agg[g]; tot=sum(v)
    print(f'{g:45s} total {tot:9d}  PARAM {v[2]:8d} ({100*v[2]/max(tot,1):5.1f}%)  ' + ' '.join(f'{C[i]}={v[i]}' for i in (0,1,3,4,5)) + '  leaves@PARAM ' + dict.__repr__(dict(lw[g])))
print('\n-- verdicts of all leaves:',dict(collections.Counter(vk(L['verdict']) for L in leaves)))
wide=[L for L in leaves if any(v[2]>0 for v in xs(L.get('X')).values())]
print('-- leaves crossing any lift at PARAM width:',len(wide),dict(collections.Counter(vk(L['verdict']) for L in wide)))
# part 2/3
print('\n-- part 2/3: uncertified leaves that crossed at PARAM width')
first=collections.Counter(); price=collections.Counter(); ex=[]
for L in wide:
    if vk(L['verdict'])=='CERTIFIED': continue
    U=us(L.get('U')); I=us(L.get('I'))
    f=L.get('F','')
    kinds={k for (n,k) in list(U)+list(I) if n==f}
    fk='+'.join(sorted(kinds)) if f else '-'
    first[(vk(L['verdict']),f,fk)]+=1
    ms=members.get((L['label'],L['box']),[])
    if not ms: price['no members run']+=1; continue
    if any(m.get('skipped') for m in ms): price['members skipped (budget)']+=1; continue
    builds=all(m['builds']=='BUILDS' for m in ms)
    fu=[ (us(m.get('U')),us(m.get('I'))) for m in ms]
    if f:
        mem_ans = all((f,'interval') not in a and (f,'interval') not in b and (f,'f64') not in a and (f,'f64') not in b for a,b in fu)
        key=f"first={f}@{fk}: members {'all answer' if mem_ans else 'some also undecided'}; builds={'all' if builds else 'not all'}"
    else:
        key=f"no log escalation ({vk(L['verdict'])}); builds={'all' if builds else 'not all'}"
    price[key]+=1
    if len(ex)<6: ex.append((L['label'],L['box'][:120],L['verdict'][:80],f,fk))
for k,v in sorted(first.items(),key=lambda x:-x[1]): print('  first escalation',k,v)
for k,v in sorted(price.items(),key=lambda x:-x[1]): print('  ',v,k)
print('\n-- leaf ms total %.1f s'%(sum(L['ms'] for L in leaves)/1e3))

# addendum (2): member outcomes of the deciding predicate
print('\n-- addendum 2: the deciding predicate at the members (neg/zero/pos/undecided summed over members) for uncertified PARAM-crossing leaves')
def ss(s):
    out={}
    for e in filter(None,(s or '').split(';')):
        k,_,v=e.rpartition('='); out[k]=list(map(int,v.split('/')))
    return out
band=collections.Counter()
for L in wide:
    if vk(L['verdict'])=='CERTIFIED': continue
    f=L.get('F','')
    ms=[m for m in members.get((L['label'],L['box']),[]) if not m.get('skipped')]
    if not f or not ms: continue
    tot=[0,0,0,0]; asked=0
    for m in ms:
        s=ss(m.get('S')).get(f)
        if s: asked+=1; tot=[a+b for a,b in zip(tot,s)]
    if asked==0: cls='not asked at the members'
    elif tot[3]>0 and tot[0]+tot[2]==0 and tot[1]==0: cls='undecided at every member too'
    elif tot[0]+tot[2]==0: cls='inside the band at the members (zero/undecided only)'
    elif tot[1]+tot[3]==0 and (tot[0]==0 or tot[2]==0): cls='clear of the band, one sign at every member'
    elif tot[0]>0 and tot[2]>0: cls='both signs across members (a real crossing)'
    else: cls='mixed: clear at some members, in band at others'
    band[(f,cls)]+=1
for k,v in sorted(band.items(),key=lambda x:-x[1]): print('  ',v,k)

# addendum (3): pair reads per leaf
print('\n-- addendum 3: bracket reads of pair values per leaf (Sym lo/hi/bracket/bounded/poison/told + lifts)')
import statistics
rows=[]; filetot=collections.Counter(); kindtot=collections.Counter()
for L in leaves:
    P=L.get('P')
    if not P: continue
    head,*rest=P.split('|'); d=dict(x.split('=',1) for x in rest)
    kinds=dict((k,int(v)) for k,_,v in (e.partition('=') for e in head.split(',') if e))
    reads=sum(kinds.values()); kindtot.update(kinds)
    for e in filter(None,d.get('files','').split(',')):
        f,_,n=e.rpartition('='); filetot[f]+=int(n)
    rows.append((reads,int(d['prune_reads']),int(d['nodes_prune']),int(d['nodes_rest'])))
if rows:
    for i,name in enumerate(['reads','prune reads','distinct nodes (prune readers)','distinct nodes (other readers)']):
        xs_=[r[i] for r in rows]
        print(f'  {name:36s} per leaf: median {statistics.median(xs_):10.0f}  mean {statistics.mean(xs_):10.1f}  max {max(xs_):9d}  total {sum(xs_)}')
    print('  by kind:',dict(kindtot))
    print('  top reader files (summed over leaves, top 40 per leaf kept):')
    for f,n in filetot.most_common(25): print('    %10d %s'%(n,f))
