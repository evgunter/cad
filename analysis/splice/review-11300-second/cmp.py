import sys,re,collections
def load(f):
    d={};pose={}
    for l in open(f,errors='replace'):
        if l.startswith('POSE'): _,i,w=l.split(' ',2); pose[int(i)]=w.strip()
        elif l.startswith('R '):
            h,s=l[2:].split(': ',1); i,k=h.split(' '); d[(int(i),k)]=s.strip()
    return d,pose
m,pm=load(sys.argv[1]);h,ph=load(sys.argv[2])
cls=lambda s:'none' if s is None else s.split(' ')[0].rstrip(':')
c=collections.Counter();lost=[];vol=[]
for k in sorted(set(m)|set(h)):
    a,b=m.get(k),h.get(k); c[(cls(a),cls(b))]+=1
    if cls(b)=='WRONG': vol.append(('HEAD',k,b))
    if cls(a)=='WRONG': vol.append(('main',k,a))
    if cls(a)=='right' and cls(b)!='right' or cls(a)=='right' and cls(b)=='right' and a.split()[-1] in('ok','EMPTY') and b.split()[-1] not in('ok','EMPTY') or 'PANIC' in (b or '') and 'PANIC' not in (a or ''): lost.append((k,a,b))
    if cls(a)==cls(b)=='right' and 'EMPTY' not in a+b and abs(float(a.split()[1])-float(b.split()[1]))>1e-5: vol.append(('DIFF',k,a+' | '+b))
for k,v in sorted(c.items()): print(k,v)
print('LOST',len(lost))
for k,a,b in lost: print(k,ph.get(k[0]),'\n   main',a[:90],'\n   head',b[:400])
print('VOL',len(vol))
for v in vol: print(v)
# identity checks on head
bad=0
for (i,k),s in h.items():
    mm=re.fullmatch(r'\((.*)\+(\w)\)',k)
    if not mm or cls(s)!='right':continue
    # A+B , A-B, A.B
    d=h.get((i,k.replace('+','-') if k.count('+')==1 else None)); e=h.get((i,k.replace('+','.') if k.count('+')==1 else None))
    r=h.get((i,'(%s-%s)'%(mm.group(2),mm.group(1)))) 
    f=lambda s:None if s is None or cls(s)!='right' else (0. if 'EMPTY' in s else float(s.split()[1]))
    v=[f(s),f(d),f(e),f(r)]
    if None not in v and abs(v[0]-v[1]-v[2]-v[3])>2e-6: bad+=1; print('IDENT',i,k,v, v[0]-v[1]-v[2]-v[3])
print('ident bad',bad)
