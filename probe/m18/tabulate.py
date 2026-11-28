import sys,re,collections
sys.path.insert(0,'/root/.local/share/cad-work/boxfinish-m4')
import m17
def tree(leaves):
    bx=[m17.box(l['box']) for l in leaves]
    n=len(leaves)
    anc=[[j for j in range(n) if m17.inside(bx[i],bx[j])] for i in range(n)]
    depth=[len(a) for a in anc]
    kids=collections.defaultdict(list)
    for i in range(n):
        if anc[i]:
            parent=max(anc[i],key=lambda j:depth[j])
            kids[parent].append(i)
    return depth,kids
def main(f):
    rows,inv,leaves,notes=m17.load([f],None)
    depth,kids=tree(leaves)
    n=len(leaves)
    def fate(i):
        if leaves[i]['verdict'].startswith('CERTIFIED'): return 'certified'
        return 'split' if kids[i] else 'refused'
    term=[i for i in range(n) if not kids[i]]
    print('leaves',n,'splits',sum(1 for i in range(n) if kids[i]),'terminal',len(term),collections.Counter(fate(i) for i in term))
    print('depth of terminal leaves: certified',dict(sorted(collections.Counter(depth[i] for i in term if fate(i)=='certified').items())),'refused',dict(sorted(collections.Counter(depth[i] for i in term if fate(i)=='refused').items())))
    print('depth of splits:',dict(sorted(collections.Counter(depth[i] for i in range(n) if kids[i]).items())))
    byctx=collections.defaultdict(list)
    for r in rows: byctx[r['ctx']].append(('ask',r['seq'],r['node'],r))
    for c,pd,nd,seq in inv: byctx[c].append(('inv',seq,nd,pd))
    def sub_ms(i):
        return leaves[i]['ms']+sum(sub_ms(k) for k in kids[i])
    tab=collections.Counter(); tms=collections.Counter(); saved=collections.Counter(); savedms=collections.Counter(); ex={}
    decnodes=collections.Counter()
    for i in range(n):
        if not kids[i]: continue
        l=leaves[i]
        m=re.search(r'deciding=(\S+)',l['first']); node=m.group(1) if m else None
        decnodes[node]+=1
        ev=[e for e in byctx[l['ctx']] if e[2]==node]
        if not ev: kind='(d) deciding node holds no undecided margin'; pred='-'
        else:
            e=max(ev,key=lambda e:e[1])
            if e[0]=='inv': kind='(c) INVALID'; pred=e[3]
            else:
                r=e[3]; pred=r['pred']
                s=set(m17.msign(v,r['bz'],r['be']) for v in r['m'])
                if 'NA' in s: kind='(d) members not evaluable'+(' (hull)' if r['flags']&1 else '')
                elif 'Positive' in s and 'Negative' in s: kind='(a) crosses: members hold both signs'
                elif len(s)==1: kind='(b) every member agrees: '+s.pop()
                else: kind='(a2) members reach the band from one side'
                ex.setdefault((kind,pred),(l['box'][:100],[ '%.3g'%v for v in r['m']],r['vlo'],r['vhi']))
        fk=sorted(fate(k) for k in kids[i])
        f2='both certified' if fk==['certified','certified'] else 'one certified' if 'certified' in fk else 'both split or refused'
        tab[(kind,pred,f2)]+=1; tms[(kind,pred,f2)]+=sum(sub_ms(k) for k in kids[i])
    print('deciding nodes of the splits:',dict(decnodes))
    print('SPLITS: kind of the parent\'s deciding margin | predicate | children -> count, leaf time under them (s)')
    for k,v in sorted(tab.items(),key=lambda kv:-kv[1]): print('  %4d  %7.1f s  %s | %s | %s'%(v,tms[k]/1e3,k[0],k[1],k[2]))
    agg=collections.Counter(); aggms=collections.Counter()
    for (kind,pred,f2),v in tab.items(): agg[(kind[:3],f2)]+=v; aggms[(kind[:3],f2)]+=tms[(kind,pred,f2)]
    print('cross-tab kind x fate:')
    for k,v in sorted(agg.items()): print('  %s %-22s %4d  %7.1f s'%(k[0],k[1],v,aggms[k]/1e3))
    for k,v in list(ex.items())[:8]: print('  e.g.',k,v)
    tot=sum(l['ms'] for l in leaves)
    print('leaf time %.0f s: in leaves that split %.0f s, end certified %.0f s, end refused %.0f s'%(tot/1e3,sum(leaves[i]['ms'] for i in range(n) if kids[i])/1e3,sum(leaves[i]['ms'] for i in term if fate(i)=='certified')/1e3,sum(leaves[i]['ms'] for i in term if fate(i)=='refused')/1e3))
if __name__=="__main__": main(sys.argv[1])
