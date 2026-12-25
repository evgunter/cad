"""cmpc.py <shapes> <base out|-> <head out> : verdicts against the truth, by share of the limit."""
import sys,re,collections
S=[l.split('; ') for l in open(sys.argv[1]) if l.strip()]
rd=lambda f:{l.split(' ',1)[0]:l.split(' ',1)[1].strip() for l in open(f) if ' ' in l}
H=rd(sys.argv[3]); B=rd(sys.argv[2]) if sys.argv[2]!='-' else {}
C=collections.Counter(); W=[]; E=collections.Counter()
for s in S:
    nm,sh,tr=s[0],float(s[9]),float(s[10]); h=H.get(nm,'MISSING'); b=B.get(nm,''); 
    if h.startswith('OK'):
        v=h.split()[2]
        if v=='NOVOL' or 'UNNAMED' in h: k='BAD OK'; W.append((nm,h[:200]))
        elif sh>=1: k='OK over limit'; W.append((nm,sh,h[:120]))
        else:
            d=abs(float(v)-tr); k='right' if d<1e-8*max(1,abs(tr)) else 'WRONG VOLUME'
            if k!='right': W.append((nm,sh,float(v)-tr,h[:100]))
    else: 
        k=h.split()[0]
        if k=='ERR': r=h.split(' ',2)[2]; r=re.match(r'\w+(\(\w+)?',r)[0]; E[(r,'under' if sh<1 else 'over')]+=1; k='ERR '+('under' if sh<1 else 'over')
        else: W.append((nm,sh,h[:200]))
    C[(b.split()[0] if b else '-',k)]+=1
    if b.startswith('OK') and (not h.startswith('OK') or abs(float(b.split()[2])-float(h.split()[2]))>1e-9): W.append(('LOST/MOVED',nm,b[:80],h[:80]))
for k,v in sorted(C.items()): print(v,*k)
print({f'{a} {b}':n for (a,b),n in E.items()})
for w in W[:14]: print(w)
