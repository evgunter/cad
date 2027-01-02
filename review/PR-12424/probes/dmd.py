import glob,re,collections
S='/tmp/claude-0/s/796556516440/scratchpad/out/'
load=lambda p:{l.split()[0]:[re.sub(r' @\d+ms','',x).strip() for x in l.split('|')] for l in open(p) if l.count('|')==2 and l.rstrip().endswith('ms')}
T=collections.defaultdict(collections.Counter)
for f in sorted(glob.glob(S+'D*.txt')):
    m=re.match(r'.*/D([\d,]+)-(.*)',f)
    if m[1]=='0': continue
    a,b=load(S+'D0-'+m[2]),load(f)
    for k in a:
        if k in b:
            for o in(1,2):
                T[m[1]]['n']+=1
                if a[k][o]!=b[k][o]:
                    T[m[1]]['diff']+=1; print(m[1],m[2],k,a[k][0],o,'\n  ',a[k][o][:130],'\n  ',b[k][o][:130])
print({k:dict(v) for k,v in T.items()})
