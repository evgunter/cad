import sys,re
from collections import Counter
f=sys.argv[1]; al=0;c=Counter()
for l in open(f):
    n,op,ou,inn,s=l.rstrip('\n').split('\t');n=int(n);al+=n
    if ou!='-':continue
    ladder=re.search(r'climb_tube|narrowest_proving|one_rung',s)
    speed=re.search(r'speed_sup@|chart_speeds',s)
    sec=re.search(r'refine_by_certificate|closed_loops|branch_a|::all@|read_all|march',s)
    fit=re.search(r'offset_fit',s)
    where='section' if sec else 'edge at attach' if 'set_face_surfaces' in s or '::attach::' in s or 'minted@' in s else 'edge at rest' if 'structural_via' in s else 'other'
    if ladder: k=('SEARCH tube ladder',where)
    elif speed: k=('fixed: speeds of a whole wall',where)
    elif sec: k=('SEARCH rest of a section',where)
    elif fit: k=('fixed: fit certificate read once/meters',where)
    elif 'structural_via' in s: k=('structural check, rest','')
    else: k=('other','')
    c[k]+=n
t=sum(c.values());print(f, f'none {t/al:.1%}')
for k,n in c.most_common(16): print(f'  {n/al:6.2%} of all {n/t:6.1%} of it {k}')
