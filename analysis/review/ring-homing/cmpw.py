"""cmpw.py <shapes> <base out|-> <head out>"""
import sys,re,collections
S=[l.rstrip('\n').split('; ') for l in open(sys.argv[1]) if l.strip()]
def rd(f):
    d={}
    for l in open(f):
        if ' ' in l: n,r=l.rstrip('\n').split(' ',1); d[n]=dict(p.split('=',1) for p in r.split(' | '))
    return d
H=rd(sys.argv[3]); B=rd(sys.argv[2]) if sys.argv[2]!='-' else {}
def kd(v,t):
    if v is None: return '-'
    if v.startswith('OK'):
        if 'BADMESH' in v: return 'BADMESH'
        return 'right' if abs(float(v.split()[1])-t)<2e-6 else 'WRONG'
    if v.startswith('EMPTY'): return 'right' if abs(t)<1e-9 else 'WRONG-EMPTY'
    return v.split()[0]
C=collections.Counter(); why=collections.Counter(); W=[]
for s in S:
    t={'holes':float(s[6]),**{p.split('=')[0]:float(p.split('=')[1]) for p in s[7].split()}}
    h=H.get(s[0]); b=B.get(s[0],{})
    if h is None: C['-','missing']+=1; continue
    for o in t:
        if o not in h and o not in b: continue
        x,y=kd(b.get(o),t[o]),kd(h.get(o),t[o]); C[x,y]+=1
        if y=='REFUSED': why[re.sub(r'[\d.e-]{3,}','#',h[o])[8:120]]+=1
        if y in('WRONG','WRONG-EMPTY','INVALID','PANIC','BADMESH') or (x=='right' and y!='right'): W.append((s[0],o,'want',t[o],'head',h.get(o,'')[:130],'base',b.get(o,'')[:90],s[3],s[4]))
for k,v in sorted(C.items(),key=lambda x:-x[1]): print(v,*k)
for k,v in why.most_common(9): print('  ',v,k)
for w in W[:12]: print(w)
