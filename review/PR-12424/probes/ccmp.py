import glob,re,os,sys,collections
S='/tmp/claude-0/s/796556516440/scratchpad/out/'
A,B=sys.argv[1],sys.argv[2]; verbose=len(sys.argv)>3
tot=collections.Counter(); T=[0,0]; slow=[]
for f in sorted(glob.glob(S+f'C{B}-*')):
    g=f.replace(f'C{B}-',f'C{A}-')
    if f.endswith('tmp') and not os.path.exists(g): g=g[:-4]
    if not os.path.exists(g): g+='.tmp'
    if not os.path.exists(g): continue
    def load(p): return {l.split()[0]:[x.strip() for x in l.strip().split('|')] for l in open(p) if l.count('|')==2 and l.rstrip().endswith('ms')}
    a,b=load(g),load(f); tag=os.path.basename(f)[1:].replace('.txt','').replace('.tmp','')
    c=collections.Counter()
    for k in b:
        if k not in a: continue
        for o in (1,2):
            m=re.match(r'(.*) @(\d+)ms',a[k][o]); n=re.match(r'(.*) @(\d+)ms',b[k][o]); x,y=m[1],n[1]; T[0]+=int(m[2]);T[1]+=int(n[2])
            if x[:2]=='ok' and y[:2]=='ok': slow.append((int(n[2])/max(1,int(m[2])),int(m[2]),int(n[2]),tag,k))
            c['n']+=1; okx,oky=x[:2]=='ok',y[:2]=='ok'; c['okA']+=okx; c['okB']+=oky
            flag=lambda s: re.search('OFFLOCUS|OUTSIDE|END_OFF|MISSED|PANIC|TURNS',s)
            if flag(x): c['badA']+=1
            if flag(y): c['badB']+=1
            kind='gain' if oky and not okx else 'LOST' if okx and not oky else 'chg' if x!=y else 'same'; c[kind]+=1
            if 'Desync' in y: c['desyncB']+=1
            if 'Desync' in x: c['desyncA']+=1
            if verbose and (kind in('LOST',) or flag(y) or (okx and oky and x!=y)): print(tag,k,a[k][0],o,kind,'\n  A',a[k][o][:200],'\n  B',b[k][o][:230])
    print(tag,dict(c)); tot.update(c)
slow.sort(); print('TOTAL',dict(tot),'ms',T,'both-ok median ratio',slow[len(slow)//2][0] if slow else None, slow[-4:])
