import re,statistics as st,collections,sys
f,a,b=sys.argv[1:4]
d=collections.defaultdict(list)
for l in open(f):
    m=re.match(r'(\S+) ROW (\S+) boxed=1 (c\d+ r\d+ s\d+) drive=([\d.]+) f64_eval=([\d.]+)',l)
    if not m: print('??',l.strip()); continue
    if m[3]!='c1 r0 s0': print('NOTE',l.strip())
    c,_,e=m[1].partition('@'); d[m[2]+('@'+e if e else ''),c].append(float(m[4]))
for x in ['pin_in_bore#v37','pin_in_bore#v0@1e-5','kitchen_sink#v4','heat_sink#v7','measured_web#v6','die_composed#v18']:
    if not d[x,a]: continue
    ps=[p-q for p,q in zip(d[x,a],d[x,b])]
    print(f"{x:22}", ' | '.join(f"{c} {st.median(d[x,c]):.2f} [{min(d[x,c]):.2f}-{max(d[x,c]):.2f}]" for c in ('main',a,b) if d[x,c]), f"  saves {st.median(ps):.2f} ({100*st.median(ps)/st.median(d[x,a]):.0f}%)",[round(p,2) for p in ps])
