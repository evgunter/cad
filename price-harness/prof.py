import collections,sys
def load(n):
    S=[[f for f in s.split('\n') if f] for s in open(n).read().split('SAMPLE\n')[1:]]
    return [s for s in S if any('drive::drive' in f for f in s)]
def short(f): return f.split('::<')[0].replace('<geom_core::sym::scalar::Sym<geom_core::interval::Interval> as ','<Sym as ')
if __name__=='__main__':
    for n in sys.argv[1:]:
        S=load(n); c=collections.Counter()
        for s in S:
            for f in {short(x) for x in s if any(k in x for k in ('topo::','sweep::','verbs::','wire::','geom_brep::','geom_core::sym','profile::','geom::'))}: c[f]+=1
        print('##',n,len(S)); [print('  ',f"{100*k/len(S):3.0f}%",f[:120]) for f,k in c.most_common(75)]
