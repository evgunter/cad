import sys,collections,statistics as st
sys.path.insert(0,'/home/user/readcost-scratch'); from an import L
lv,rd=L(sys.argv[1]); nl=len(lv)
g=collections.defaultdict(list)
for r in rd: g[(r['pred'],r['kind'])].append(r)
rows=[]
for k,v in g.items():
    rows.append((sum(r['ns'] for r in v)/nl/1e6, k, len(v)/nl, st.median(r['reach'] for r in v), max(r['reach'] for r in v), sum(r['miss'] for r in v)/nl, st.median(r['ns'] for r in v)/1e3, collections.Counter(r['cls'].split(':')[0] for r in v).most_common(2)))
rows.sort(reverse=True)
print('ms/leaf pred kind reads/leaf reach_med reach_max misses/leaf us_med classes')
for r in rows[:12]: print(f"{r[0]:8.1f} {r[1][0]:32s} {r[1][1]} {r[2]:6.1f} {r[3]:7.0f} {r[4]:7d} {r[5]:9.0f} {r[6]:8.0f} {r[7]}")
