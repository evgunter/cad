import sys,re,collections
exec(open('/home/user/cmpw.py').read().split("H=rd(")[0]); H=rd(sys.argv[3]); B=rd(sys.argv[2]); C=collections.Counter(); W=[]; why=collections.Counter()
def k(d,V):
    if not d or 'A' not in d: return 'nohole:'+(d or {}).get('holes','-').split()[0]
    a,b=d['A'],d['B']
    if a.startswith('REFUSED'): return 'REFUSED'
    v=[0 if x=='EMPTY' else float(x.split()[1]) if x.startswith('OK') else None for x in(a,b)]
    if None in v: return 'BAD'
    return 'right' if abs(sum(v)-V)<2e-6 else 'WRONG'
for s in S:
    if s[0] not in H or s[0] not in B: C['-','missing']+=1; continue
    V=float(s[6]); h,b=H[s[0]],B[s[0]]; x,y=k(b,V),k(h,V); C[x,y]+=1
    if y=='REFUSED': why[re.sub(r'[\d.e-]{3,}','#',h['A'])[8:90]]+=1
    if y in('BAD','WRONG') or (x=='right' and (y!='right' or h['A'].split()[:2]!=b['A'].split()[:2])): W.append((s[0],s[3],s[4],h.get('A','')[:150],h.get('B','')[:60],'base',b.get('A','')[:60],b.get('B','')[:40],'V',V))
for q,n in C.most_common(): print(n,*q)
for q,n in why.most_common(6): print('  ',n,q)
for w in W[:8]: print(w)
