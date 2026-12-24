import glob,os,sys
S='/tmp/claude-0/s/796588781816/scratchpad/bad/'
def rd(p):
    d={}
    if not os.path.exists(p): return d
    for l in open(p):
        if l.startswith('ROW'):
            k,v=l[4:].rstrip().split(' | ',1); d[k]=v
    return d
for f in sorted(glob.glob(S+'*.nrg')):
    a,b=rd(f),rd(f[:-3]+'m2'); g={}
    for t,d in(('new',a),('main',b)):
        for k,v in d.items():
            G=float(k.split(' g=')[1].split()[0]) if ' g=' in k else None; w=v.split()
            if G is None: continue
            g.setdefault(G,{}).setdefault(t,[]).append(w[0][:4]+(':'+w[1][:12] if w[0]=='Refused' else ''))
    print('==',os.path.basename(f)[:-4])
    for G in sorted(g,reverse=True): print('  %10g new %s | main %s'%(G,' '.join(g[G].get('new',['-'])),' '.join(g[G].get('main',['-']))))
