import sys,glob,re,collections
"""one-leaf runs: outcome and each node's escalated predicates"""
D=sys.argv[1]
for f in sorted({g.rsplit('.',1)[0] for g in glob.glob(f'/home/user/swp-out/{D}/*.main')+glob.glob(f'/home/user/swp-out/{D}/*.del')}):
    print('##',f.split('/')[-1])
    for t in('main','del'):
        try: L=open(f'{f}.{t}').read().split('\n')
        except FileNotFoundError: continue
        row=next((l for l in L if l.startswith('ROW ')),None)
        if not row: print('  ',t,L[0]); continue
        p=row.split('|'); why='|'.join(p[3:-1]); pr=re.search(r'predicate: "([\w:]+)"',why); k=re.match(r'\w*',why)[0]; u=re.search(r'ordinal: (\d+)',why)
        print('  ',t,p[2],k,pr[1] if pr else '','node'+u[1] if u else '',p[-1]+'s')
        for l in L:
            if l.startswith('   NODE'):
                e=re.search(r'esc_box (\{.*?\}) part (.*?) err (.*)',l); n=re.search(r'Some\("(\w+)',l)
                pa=re.sub(r'Some|[\\"()]','',e[2]); print('       ',n and n[1],e[1].replace('"',''),'| part',pa[:130],'| err',e[3][:140])
