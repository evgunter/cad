import sys,collections
def rd(f):
    d=collections.defaultdict(dict)
    for l in open(f):
        w=l.split(); d[int(w[1])][w[0]]=w[2:]
    return d
for x in sys.argv[1:]:
    h,b=rd(x+'.head1'),rd(x+'.base'); c=collections.Counter()
    for i in sorted(set(h)|set(b)):
        for k in 'FIC':
            a=(h[i].get(k) or h[i].get(k+'E')); q=(b[i].get(k) or b[i].get(k+'E'))
            c[k+(' same ' if a==q else ' DIFF ')+('read' if k in b[i] else 'refused')]+=1
        for k,p in (('F','D'),('I','B')):
            if k in h[i]: c[p+' vs '+k+(' same' if h[i].get(p)==h[i][k] else ' REFUSED '+str(h[i].get(p+'E')) if p not in h[i] else ' DIFF')]+=1
            if p in b[i] and p not in h[i]: c['dual '+p+' read at base, refused now']+=1
            if p not in b[i] and p in h[i]: c['dual '+p+' newly read']+=1
            if ('C' in h[i])!=(p in h[i]): c[f'cert {"C" in h[i]} dual {p in h[i]} '+str(h[i].get('CE'))+str(h[i].get(p+'E'))]+=1
    print(x,len(h)); [print('  ',v,k) for k,v in sorted(c.items())]
