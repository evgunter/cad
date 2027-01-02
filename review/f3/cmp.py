import sys,collections,re
def rd(p):
    d={}
    for l in open(p):
        f=l.rstrip('\n').split('|',2)
        if len(f)==3: d[f[0],f[1]]=f[2]
    return d
def cls(s):
    w=s.split()
    if w[0]=='OK': return 'OK-valid' if 'valid:0' in s else 'OK-INVALID '+(re.findall(r'\[(\w+)',s)+['?'])[0]
    if w[0]=='ERR': return 'ERR '+w[1].split('(')[0]
    return w[0]
for k in sys.argv[1:]:
    for e in('1e-9','1e-6','1.37e-12'):
        try: a,b=rd(f'd/{k}.{e}.probe-base.out'),rd(f'd/{k}.{e}.probe-head.out')
        except OSError as x: print(x); continue
        c=collections.Counter(); ex={}
        for key in a.keys()&b.keys():
            if a[key]!=b[key]:
                t=(cls(a[key]),cls(b[key]))
                if t[0].startswith('OK') or t[0]=='EMPTY' or t[0]!=t[1]: c[t]+=1; ex.setdefault(t,(key,a[key][:160],b[key][:160]))
        print('==',k,e,len(a),len(b),'common',len(a.keys()&b.keys()))
        for t,n in c.most_common():
            print('  ',n,t[0],'->',t[1])
            if t[0].startswith('OK') or t[0]=='EMPTY': print('      ',ex[t])
