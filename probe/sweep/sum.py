import sys,glob,re,os
"""sum.py DIR.. : one line a case; the later dir wins where it has the result"""
R={}
for d in sys.argv[1:]:
    for f in glob.glob(f'/home/user/swp-out/{d}/*.main')+glob.glob(f'/home/user/swp-out/{d}/*.del'):
        L=open(f).read().split('\n'); e=L[0].split(); 
        row=next((l for l in L if l.startswith('ROW ')),None); nodes=[l.strip() for l in L if l.startswith('   NODE')]
        R[(int(e[1]) if e[1].isdigit() else e[1],e[2])]=dict(k=e[3],row=row,nodes=nodes,e=L[0])
names=dict((int(l.split()[1]),l.split(None,2)[2].strip()) for l in open('/home/user/swp-out/narrow.main'))
def cls(r):
    if r is None: return None
    if not r['row']: return 'none:'+r['k'],'',''
    p=r['row'].split('|'); c=p[2]; why='|'.join(p[3:-1])
    m=re.match(r'c(\d+) r(\d+)',c)
    if not m: return 'err',c,p[3]
    ok=m[2]=='0'; kind=re.match(r'\w*',why)[0]
    pr=re.search(r'predicate: "([\w:]+)"',why); nd=re.search(r'ordinal: (\d+)',why); st=re.search(r'at: (\w+\(.*?\)\))',why)
    return ('cert' if ok else 'ref'),c,' '.join(x for x in[kind,pr and pr[1],nd and 'node'+nd[1],st and st[1]] if x)+' '+p[-1]+'s'
if __name__=='__main__':
    for i in sorted({k[0] for k in R},key=str if any(isinstance(k[0],str) for k in R) else int):
        a,b=cls(R.get((i,'main'))),cls(R.get((i,'del')))
        flag=' <<<MAIN ONLY' if a and b and a[0]=='cert' and b[0]=='ref' else ' <<<DEL ONLY' if a and b and b[0]=='cert' and a[0]=='ref' else ''
        print(i,names.get(i,i),'| MAIN',a,'| DEL',b,flag)
