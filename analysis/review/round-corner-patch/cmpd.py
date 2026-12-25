"""cmpd.py <shapes> <base> <head> : random requests: both sides, and the volume between all rounded and whole"""
import sys,re,collections
S=[l.split('; ') for l in open(sys.argv[1]) if l.strip()]
rd=lambda f:{l.split(' ',1)[0]:l.split(' ',1)[1].strip() for l in open(f) if ' ' in l}
H=rd(sys.argv[3]); B=rd(sys.argv[2]) if sys.argv[2]!='-' else {}
C=collections.Counter(); W=[]
kd=lambda x:'OK' if x.startswith('OK') else (re.match(r'(\w+)( \d+ )?(\w+(\((\w+))?)?',x)[0].split(' ',2)[-1] if x else '-')
for s in S:
    h=H.get(s[0],'MISSING'); b=B.get(s[0],''); C[(kd(b),kd(h))]+=1
    if h.startswith(('PANIC','INVALID','MISSING')) or 'UNNAMED' in h or 'NOVOL' in h: W.append((s[0],s[5],s[6],h[:300],'| base',b[:200]))
    if h.startswith('OK') and 'NOVOL' not in h:
        v=float(h.split()[2]); lo,hi=float(s[10]),float(s[11]); lo-= (hi-lo)*1.2 if s[5]=='c' else 0
        if not lo-1e-6<=v<=hi+1e-6: W.append(('OUT OF BOUNDS',s[0],s[5],v,lo,hi))
        if b.startswith('OK') and abs(float(b.split()[2])-v)>1e-10: W.append(('MOVED',s[0],b[:90],h[:90]))
    if b.startswith('OK') and not h.startswith('OK'): W.append(('LOST',s[0],s[6],h[:200]))
for k,v in sorted(C.items(),key=lambda x:-x[1]): print(v,*k)
for w in W[:20]: print(w)
