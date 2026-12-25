import re,sys
h={l.split()[0]:l for l in open(sys.argv[1])}; b={l.split()[0]:l for l in open(sys.argv[2])}
g=lambda l,k:re.search(k,l).group(1)
f=bx=0; cert=[0,0]
for k in b:
    H,B=h[k],b[k]
    if g(H,r'f64 e=(\w+)')!=g(B,r'f64 e=(\w+)'): f+=1; print('f64 differs',k)
    if 'box e' in B:
        if g(H,r'box e=(\w+)')!=g(B,r'box e=(\w+)'): bx+=1; print('box differs',k)
        cert[0]+=' CERT' in H; cert[1]+=' CERT' in B
        if ' CERT' in B and ' CERT' not in H: print('LOST',k)
print(len(b),'f64 diff',f,'box diff',bx,'cert head/base',cert)
hv=[h[k] for k in b]
for n in ['true)) dmin','FALSEFINAL',' BAD','INGAP','LANES','n=0 esc=0 d']: print(n,sum(n in l for l in hv),sum(n in l for l in b.values()))
for k in ['00000011','00000086','00000237','00000508']:
    if k in b: print(b[k][:230])
