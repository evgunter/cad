import re,os,collections
c=collections.Counter()
for s in range(1,41):
    try: l=open(f'ref/{s}').read()
    except: continue
    d=dict(re.findall(r'(\w+)=(-?[\d.]+|NaN)',l))
    for eps in ('1e-9','1e-6'):
      for op in ('U','I','AB','BA'):
        if op not in d or d[op]=='NaN': continue
        e={}
        for b in ('main','head'):
            try: t=open(f'out/{b}.{eps}.{s}.{op}').read()
            except: continue
            m=re.search(r'\| (\S+) (\S+) (\S+) A=(\S+) t=\S+$',t.strip())  # finest reading
            if m: e[b]=(float(m[2])-float(d[op]),float(m[3]),float(m[4]))
        for b in e:
            off,pad,A=e[b]; allow=pad+float(eps)*A
            c[eps,b,'in' if abs(off)<=allow else 'out']+=1
            if abs(off)>max(allow,3e-7): print(s,op,eps,b,'off %.2e pad %.1e epsA %.1e'%(off,pad,float(eps)*A), l.split('\t')[2][:60] if 0 else '')
print(dict(c))
