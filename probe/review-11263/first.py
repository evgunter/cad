import glob,os,collections
o='/tmp/claude-0/s/412461550215/scratchpad/o/'
def rd(f):
    d=collections.OrderedDict()
    for l in open(f):
        p=l.rstrip('\n').split(' ',2)
        if len(p)==3 and p[0] not in('ORDER','VOLBAD') and '/' in p[0]: d[(p[0],p[1])]=p[2]
    return d
core=lambda x:' '.join(y for y in x.split() if y[:1]!='U') if x[:4]=='BODY' else x
for h in sorted(glob.glob(o+'*.h')):
    m=h[:-1]+'m'
    if not os.path.exists(m): continue
    A,B=rd(m),rd(h); 
    for k in B:
        a=A.get(k)
        if a and core(a)!=core(B[k]) and a[:3]!='ERR': print(k,'\n  M',a[:170],'\n  H',B[k][:230])
