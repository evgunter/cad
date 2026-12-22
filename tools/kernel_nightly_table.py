import json,glob,os,datetime as D
rows=['kernel/validate/tier23_washer','kernel/build/extrude','kernel/boolean/two_bricks','kernel/mass_props/washer','tessellate/washer/1e-6']
f=sorted(glob.glob('/home/claude/cad/docs/perf-data/criterion/*.json'))
print('| date (UTC) | commit | CPU | validate µs | extrude µs | union µs | mass props µs | tess 1e-6 ms |\n|---|---|---|---|---|---|---|---|')
for p in f:
    e,s=os.path.basename(p)[:-5].split('-'); d=json.load(open(p)); b=d['benchmarks']; c=d.get('environment',{}).get('cpu_model','?')
    v=[b.get(r,{}).get('median_ns') for r in rows]
    c=c.replace('Intel(R) Xeon(R) ','Xeon ').replace('AMD EPYC ','EPYC ').replace(' 64-Core Processor','').replace('Platinum ','')
    fm=lambda x,k:'' if x is None else f'{x/k:.1f}'
    print(f"| {D.datetime.fromtimestamp(int(e),D.UTC):%Y-%m-%d} | {s} | {c} | "+' | '.join(fm(x,1e6 if i==4 else 1e3) for i,x in enumerate(v))+' |')
