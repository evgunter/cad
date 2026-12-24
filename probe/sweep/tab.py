import sys,glob,re,os
D=sys.argv[1] if len(sys.argv)>1 else ""; mode=sys.argv[2] if len(sys.argv)>2 else 'all'
def rd(f):
    if not os.path.exists(f): return None
    L=open(f).read().split('\n'); row=next((l for l in L if l.startswith('ROW ')),None)
    if not row: return ('none',re.search(r' (timeout|mem|rc) ',L[0])[1],'')
    p=row.split('|')
    if 'DRIVE-ERR' in row: return ('err',p[3][:120],'')
    c=re.match(r'c(\d+) r(\d+)',p[2]); why='|'.join(p[3:-1])
    pr=re.search(r'predicate: "([\w:]+)"',why); k=re.match(r'\w*',why)[0]
    N=[]
    esc={re.search(r'ordinal: (\d+)',l)[1]:(re.findall(r'(?:lo|hi): ([-\d.einf]+)',l)[:2]) for l in L if l.startswith('   ESC')}
    for l in L:
        if l.startswith('   NODE'):
            e=re.search(r'esc_box (\{.*?\}) part (.*?) err (.*)',l); n=re.search(r'Some\("(\w+)',l)[1]
            if n=='Place' and 'None' not in e[3]: continue
            pa=re.findall(r'\\"([\w:]+)\\", (\w+)',e[2]); at=re.search(r'Some\("(\d+):',e[2])
            er=re.findall(r'predicate: Some\(\\?"([\w:]+)',e[3])+re.findall(r'decision: (\w+\(?\w*)',e[3])[:1]+re.findall(r'(ChartResidual|IncidenceRefusal\(\w+)',e[3])
            s=n+(' esc '+e[1].replace('"','') if e[1]!='{}' else '')+(f' part@{at[1]} '+'/'.join(' '.join(x) for x in pa) if at else '')+(' err '+(','.join(er) or e[3][:60]) if e[3]!='None' else '')
            N.append(s)
    return ('cert' if c[2]=='0' else 'ref',p[2]+' '+k+(' '+pr[1] if pr else ''),' ; '.join(N)+(f' margins {esc}' if esc else ''))
if __name__=='__main__':
    for f in sorted({g.rsplit('.',1)[0] for g in glob.glob(f'/home/user/swp-out/{D}/*.main')+glob.glob(f'/home/user/swp-out/{D}/*.del')}):
        a,b=rd(f+'.main'),rd(f+'.del'); n=f.split('/')[-1]
        if mode=='diff' and a and b and a[0]==b[0]: continue
        if a and b and a[0]==b[0]=='cert' and a[1]==b[1]: print(n,'| BOTH',a[1]); continue
        print(n,'| MAIN',a,'\n      | DEL ',b)
