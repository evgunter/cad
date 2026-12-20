import sys, collections
rows=[]
for path in sys.argv[1:]:
    for l in open(path):
        f=l.rstrip('\n').split('\t')
        if f[0]!='TIMING': continue
        d={'test':f[1],'via':f[2]}
        for kv in f[4:]:
            k,_,v=kv.partition('=')
            d[k]=v
        d['full_s']=float(d['full'].split('x')[0]); d['between_s']=float(d['between'].split('x')[0])
        d['ins']=d['full_s']-d['between_s']; d['emb_s']=float(d['emb_total'])
        rows.append(d)
mode=None
for d in rows:
    print(f"{d['test'][-70:]:70} {d['via'][4:]:6} s={d['solids']} p={d['plane']:>3} c={d['curved']:>3} full={d['full_s']*1e3:9.3f} ins={d['ins']*1e3:9.3f} errs={d['errs']}/{d['errs_between']} isf={d['insolid_findings']} emb={d['emb_s']*1e3:10.3f} {d['emb'][:60]}")
