import re,sys
S='/tmp/claude-0/s/555151021990/scratchpad'
D=sys.argv[1]
SH=0.616
def sh(s):
    for a,b in [('the pattern of the copy of Extrude','the pattern of Extrude'),('the pattern of the pattern of','PP of'),('the pattern of','P of'),('PP of Extrude','PP'),('P of Extrude','P')]: s=s.replace(a,b)
    return s
def fams(h):
    # name -> list of (count, unit volume); from the features in the header
    f={'P':[(3,1.0)]}; last=None
    for x in re.findall(r'(\w+)(?:\((\d)(?:, (\d))?\))?',h[h.rindex(' [')+2 if ' then ' not in h else 0:]):
        n=x[0]
        if n=='Shell': f.setdefault('Shell',[]).append((1,SH)); last=('Shell',1,SH)
        elif n=='EachShell': f.setdefault('Shell',[]).append((3,SH)); last=('Shell',3,SH)
        elif n=='Stack': f.setdefault('PP',[]).append((6,1.0)); last=('PP',6,1.0)
        elif n=='RowOfLast' and last: 
            nm='P of '+last[0] if last[0]!='PP' else 'P of PP'; f.setdefault(nm,[]).append((last[1]*2,last[2])); last=(nm,last[1]*2,last[2])
        elif n=='ShellOfLast' and last: f.setdefault('Shell',[]).append((last[1],SH)); last=('Shell',last[1],SH)
        elif n=='Cut': f.setdefault('Subtract',[]).append((1,1.0)); last=('Subtract',1,1.0)
        elif n=='Union': f.setdefault('Union',[]).append((1,2.0)); last=('Union',1,2.0)
        elif n=='Split': f['the above half of Split']=[(1,.6)]; f['the below half of Split']=[(1,.4)]
    return f
def items(s): return [t for t in re.split(r', (?![^\[]*\])| and ',s) if t]
def vols(s,f):
    """possible volumes of a list of names"""
    its=items(s); out=[]; 
    for it in its:
        if ' but ' in it: a,b=it.split(' but '); out.append(['but',a,[b]]); continue
        m=re.match(r'(.*)\[[\d, ]+\]$',it)
        if m and out and out[-1][0]=='but' and out[-1][1]==m.group(1): out[-1][2].append(it); continue
        out.append(['one',m.group(1),1] if m else ['all',it])
    res={0.0}
    used={}
    for o in out:
        n=o[1]
        if n not in f: return None
        if o[0]=='one': c=[max(f[n])[1]] if f[n] else []
        elif o[0]=='but': c=[(k-len(o[2]))*u for k,u in f[n] if k>1]
        else: c=[k*u for k,u in f[n]]
        res={round(r+x,3) for r in res for x in c}
    return res
h=None;bad=0;n=0;skip=0
import glob
for t in sorted(glob.glob(f'{S}/{D}/[ts]_*.txt')):
    for l in open(t,errors='replace'):
        l=re.sub(r'^test .* \.\.\. (?===)','',l.rstrip())
        if l.startswith('=='): h=l; continue
        if not h or 'grid' in h or 'mated' in h: continue
        m=re.match(r'\s+(.*?): (\S+) -> (\S+) "([^"]*)"',l)
        if not m: continue
        who,b,a,lab=m.groups(); lab=sh(lab).split(' beside ')[0]
        try: b=float(b) if b!='none' else 0.0; a=float(a)
        except ValueError: continue
        if lab in('Add to the product',) or lab.startswith('Move') or 'the rest of' in lab: skip+=1; continue
        f=fams(h)
        lab2=lab[0].lower()+lab[1:]
        placed=None
        if ' into the world and ' in lab2: placed,lab2=lab2.split(' into the world and '); placed=placed.split(' ',1)[1]
        m2=re.match(r'(?:add (?:(.*?) )?to the product(?:, replacing (.*))?|replace (.*) in the product)$',lab2)
        if not m2: print('??',h,l[:200]); continue
        add,rep,rep2=m2.groups()
        if lab2.startswith('add to the product'): add=placed
        plus=vols(add,f) if add else {0.0}
        minus={0.0}
        rp=rep or rep2
        ok=plus is not None
        if rp and ok:
            # "A with B and C with D"
            parts=re.split(r' with ',rp)
            seq=[parts[0]]
            for p in parts[1:-1]:
                i=p.rfind(' and '); seq+= [p[:i],p[i+5:]] if i>=0 else [p]
            seq.append(parts[-1])
            goes=seq[0::2]; comes=seq[1::2]
            if rep2:
                for c in comes:
                    v=vols(c,f); ok=ok and v is not None
                    if ok: plus={round(x+y,3) for x in plus for y in v}
                for g in goes:
                    v=vols(g,f)
                    if v is None: ok=False;break
                    # a whole family named goes with what the list had of it
                    v=v|({1.0,2.0,3.0} if g=='P' else set()); minus={round(x+y,3) for x in minus for y in v}
            elif b>0:
                for c in comes:
                    v=vols(c,f); ok=ok and v is not None
                    if ok: plus={round(x+y,3) for x in plus for y in v}|plus
                for g in goes:
                    v=vols(g,f)
                    if v is None: ok=False;break
                    v=v|({1.0,2.0,3.0} if g=='P' else set()); minus={round(x+y,3) for x in minus for y in v}
        if not ok: skip+=1; print('unread',h[:80],lab[:150]); continue
        n+=1
        if not any(abs(b+p-q-a)<0.003 for p in plus for q in minus):
            bad+=1; print(f'{h}\n   {who}: {b} -> {a} "{lab}"  named {sorted(plus)} less {sorted(minus)}')
print('read',n,'wrong',bad,'skipped',skip)
