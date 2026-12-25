import sys; sys.argv=[sys.argv[0]]+sys.argv[1:]
exec(open('truth.py').read().split('import collections')[0])
import collections
fn,eps=sys.argv[1],mpf(sys.argv[2]); rows=[]; c=collections.Counter()
for idx,l1,l2 in parse(fn):
    s,t=shape(l1),shape(l2); P,g=pts(s,t)
    deep=max([min(inside(s,p),inside(t,p)) for p in P] or [mpf(-1)])
    # farthest any end stands from the other segment's carrier
    def off(s,p):
        v=s[1]
        if s[0]=='A': return abs(sqrt((p[0]-v[4])**2+(p[1]-v[5])**2)-v[6])
        l=sqrt((v[2]-v[0])**2+(v[3]-v[1])**2); return abs((v[2]-v[0])*(p[1]-v[1])-(v[3]-v[1])*(p[0]-v[0]))/l
    e=min([off(t,p) for p in ends(s)]+[off(s,p) for p in ends(t)])
    rows.append((deep,e,g,idx,l1,l2)); c['crosses, deep>Ke' if deep>10*eps else 'crosses' if deep>0 else 'no crossing']+=1
rows.sort(key=lambda r:-min(r[0],r[1])); print(fn,dict(c))
for r in rows[:3]: print('  cross depth',mp.nstr(r[0],4),'nearest end off carrier',mp.nstr(r[1],4),'clearance',mp.nstr(r[2],4),r[3],' '.join(r[4]),'|',' '.join(r[5]))
