import math,sys
sys.argv=['x','2']
src=open('../r8/an.py').read().split("base=load(")[0]
for V in ['2','3']:
    g={'__name__':'x'}; sys.argv=['x',V]
    import os; os.chdir('/home/user/cdw-scratch/r8'); exec(src,g)
    load,ok,placed=g['load'],g['ok'],g['placed']
    cols={'main':load(f'v{V}_base.tsv'),'anchor':load(f'../r9/v{V}_anchor.tsv'),'own':load(f'../r9/v{V}_own.tsv')}
    keys=list(cols['main'])
    for name,d in cols.items():
        cert=[k for k in keys if ok(d[k][0])]
        wrong=[k for k in cert if placed(k,d[k][0])!='ok']
        print(f"v{V} {name:7s} answered {len(cert):5d} refused {len(keys)-len(cert):5d} wrong {len(wrong):3d}", end='')
        if name!='main':
            m=cols['main']; lost=[k for k in keys if ok(m[k][0]) and not ok(d[k][0])]
            print(f"  main-answered now refused {len(lost)}", end='')
            if lost[:3]: print(' e.g.', lost[:3], end='')
        print()
    os.chdir('/home/user/cdw-scratch/r9')
