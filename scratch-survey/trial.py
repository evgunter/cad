import re,glob,subprocess,collections
S='./'
n=0; was={}
for t in sorted(glob.glob(S+'g/*.txt')):
    seed=t.split('/')[-1][0]; v={}
    R=[l.rstrip('\n').split('\t') for l in open(t,errors='replace')]
    for r in R:
        if r[3]=='eps' and r[4]=='BACK': v[(r[1],r[2])]=re.search(r'Ok\(\(([\d.e-]+), ([\d.e-]+)\)\)',r[5]).groups()
    for r in R:
        if r[3] in('r7','r8') and r[4]=='REFUSED' and (r[1],r[2]) in v:
            f=f'{r[1]}-{r[2]}-{r[3]}'
            o=subprocess.run(['python3','-I',S+'move_end_rows.py',f'{S}g/{seed}/{f}.step',f'{S}g3/{seed}-{f}.step'],capture_output=True,text=True).stdout
            m=re.search(r'(\d+) poles moved',o)
            if not m or m[1]=='0': subprocess.run(['rm','-f',f'{S}g3/{seed}-{f}.step']); continue
            n+=1; was[f'{seed}-{f}']=r[5]
            a,b=v[(r[1],r[2])]; open(f'{S}g3/{seed}-{f}.volume','w').write(f'{a} {float(b)*3+1e-6*float(a)}')
print(n,'files',collections.Counter(was.values()))
