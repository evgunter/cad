import re,collections
S='/tmp/claude-0/s/478426136629/scratchpad/'
def done(*ps):
    s=set()
    for p in ps: s|={m.group(1) for m in re.finditer(r'(?:PASS|FAIL) \[[^\]]*\] \(\s*\d+/\d+\) sweep::all (\S+)',open(p,errors='replace').read())}
    return s
def gate(*ps):
    d=collections.defaultdict(list)
    for p in ps:
        for l in open(p,errors='replace'):
            if l.startswith('TMPGATE'):
                t=re.search(r'test=(\S+)',l).group(1); d[t].append(re.sub(r' receipt=.*','',l.strip()))
    return d
B=(S+'my-census-base.txt.build',S+'rest-cbase.build'); H=(S+'h87.build',S+'rest-chead.build')
both=done(*B)&done(*H)
gb,gh=gate(*B),gate(*H); lb,lh=gate(S+'meas/final-census-base.txt'),gate(S+'meas/final-census-head.txt')
cat=lambda x:'Embedded' if 'verdict=Embedded' in x else 'Crosses' if 'verdict=Crosses' in x else 'Budget' if 'Budget' in x else 'R:Vertex' if 'shared: Vertex' in x else 'R:Edge' if 'shared: Edge' in x else 'other'
c=lambda d,ts:collections.Counter(cat(x) for t in ts for x in d[t])
print('tests run by me in both:',len(both),'asks',sum(len(gb[t]) for t in both))
print('mismatch vs lane / base vs head:',[t for t in sorted(both) if sorted(gb[t])!=sorted(lb[t]) or sorted(gh[t])!=sorted(lh[t]) or sorted(gb[t])!=sorted(gh[t])])
print('mine base',dict(c(gb,both))); print('mine head',dict(c(gh,both)))
rest=set(lb)-both; print('from the lane only:',len(rest),'tests',sum(len(lb[t]) for t in rest),'asks', dict(c(lb,rest)), 'lane head', dict(c(lh,rest)))
print(sorted(rest))
cr=lambda d,ts:sorted(x for t in ts for x in d[t] if cat(x)=='Crosses')
print('my crosses byte-identical base/head:',cr(gb,both)==cr(gh,both),len(cr(gb,both)))
