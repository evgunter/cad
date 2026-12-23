import collections
from tab import rd
from sum import names
C=collections.defaultdict(list)
for i in range(197):
    d='r0' if i<120 else 'p1'
    a,b=(rd(f'/home/user/swp-out/{d}/{i}.{t}') for t in('main','del'))
    if a is None or b is None: k='MISSING'
    elif 'none' in(a[0],b[0]): k='none: both' if a[0]==b[0] else f'none: main {a[0]}, del {b[0]}'
    elif a[0]==b[0]=='cert': k='both'+('' if a[1]==b[1] else ' (leaves differ)')
    elif a[0]=='cert': k='main only'
    elif b[0]=='cert': k='del only'
    else: k='refuse same' if a[1:]==b[1:] else 'refuse differ'
    C[k].append((i,names[i],a,b))
print({k:len(v) for k,v in C.items()})
for k,v in C.items():
    if k!='both':
        print('##',k)
        for x in v: print(x[0],x[1],'|',x[2][1:],'|',x[3][1:])
