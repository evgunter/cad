"""cmp.py MAIN OTHER DIR...: certificates lost and gained by name, with what OTHER leaves open; what did not end."""
import sys,re,glob,os,collections
A,B=sys.argv[1:3]
def rd(p):
    s=open(p,errors='replace').read(); h=s.split('\n',1)[0]
    k=re.search(r' (ok|mem|timeout|rc) rc=',h)[1]; m=re.search(r'^ROW [^\n]*?\|(c(\d+) r(\d+) s\d+)\|',s,re.M)
    o=re.findall(r'(?:OPEN|PART|WHY|ERR)\d*[^\n]*',s); return k,m and m[1],bool(m) and int(m[2])>0 and m[3]=='0',[x[:230] for x in o if x.startswith(('OPEN','WHY','ERR'))][:3],float(h.rsplit('=',1)[1])
for d in sys.argv[3:]:
    N=collections.Counter(); L=[];G=[];U=[];t=[0,0]
    for p in sorted(glob.glob(f'{d}/*.{A}')):
        q=p[:-len(A)]+B; n=os.path.basename(p)[:-len(A)-1]
        if not os.path.exists(q): N['one side only']+=1; continue
        a,b=rd(p),rd(q)
        if a[0]!='ok' or b[0]!='ok': U.append((n,a[0],a[1],b[0],b[1]));
        if a[0]=='ok' and b[0]=='ok':
            N['both ended']+=1; N['certify both']+=a[2] and b[2]; N['neither']+=(not a[2]) and not b[2]; t[0]+=a[4]; t[1]+=b[4]
        if a[2] and not b[2]: L.append((n,b[0],b[1],b[3]))
        if b[2] and not a[2]: G.append((n,a[0],a[1]))
    print(f'== {d}',dict(N),f'seconds {t[0]:.0f} {t[1]:.0f}'); print('LOST',len(L)); [print('  ',*x) for x in L]; print('GAINED',len(G)); [print('  ',*x) for x in G]; print('NOT ENDED',len(U)); [print('  ',*x) for x in U]
