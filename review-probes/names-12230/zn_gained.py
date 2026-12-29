"""zn_gained.py: names in both operand orders, apart for scenes that panicked on the base; reads o-p0-<set>-*.txt and o-p0b-<set>-*.txt here"""
import glob
import sys,re,collections
def L(b,s):
    R={};cur=None;pan=set()
    for f in glob.glob(f'o-{b}-{s}-?.txt'):
        for l in open(f):
            p=l.rstrip('\n').split('\t')
            if p[0]=='P': pan.add(p[1])
            if p[0] in 'BX' and len(p)>2: R[p[1],p[2]]=[p[0],[]]
            if p[0]=='N': R[p[1],p[2]][1].append('\t'.join(p[3:]))
    return R,pan
def n(v):
    r=[]
    for l in v:
        l=re.sub(r', through read [0-9a-f]{12} at node <\d+>','',l); l=re.sub(r' of node <1[2-9]>| of node <[2-9][0-9]>','',l); l=re.sub(r'step [0-9a-f]{12}','step',l)
        k,nm,pos=l.split('\t'); 
        # sort operands of a pair
        nm=re.sub(r'\((.*?)\) and \((.*?)\)',lambda m:'{'+' & '.join(sorted(m.groups()))+'}',nm)
        r.append((k,nm if 'conventional' in nm or pos[0]!='V' else nm+' '+pos))
    return collections.Counter(r)
for s in ('cutins','rims'):
    H,_=L('p0',s); B,pan=L('p0b',s); d=collections.Counter()
    for (sc,a),v in H.items():
        if v[0]!='B': continue
        g='gained' if sc in pan else 'as base'
        for o in ('=Ibt','=Itb'),('=Ubt','=Utb'):
            if a==o[0] and H.get((sc,o[1]),'X')[0]=='B':
                x,y=n(v[1]),n(H[sc,o[1]][1]); d[g,x==y]+=1
                if x!=y and d[g,False]<4: print(g,sc,a,list((x-y).items())[:2],list((y-x).items())[:2])
        d[g,'tied']+=sum(1 for l in v[1] if not l.startswith('one')); d[g,'names']+=len(v[1])
    print(s,dict(d))
