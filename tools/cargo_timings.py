# cargo_timings.py <target dir> <n>: the n longest units of the newest `cargo … --timings` report there.
import re,json,glob,os,sys
f=max(glob.glob(sys.argv[1]+'/cargo-timings/cargo-timing-2*.html'),key=os.path.getmtime)
s=open(f).read(); u=json.loads(re.search(r'const UNIT_DATA = (\[.*?\]);\n',s,re.S).group(1))
u.sort(key=lambda x:-x['duration'])
for x in u[:int(sys.argv[2])]: print(x['name'],x['target'],x['mode'],round(x['start'],1),round(x['duration'],1))
print('sum',sum(x['duration'] for x in u),'end',max(x['start']+x['duration'] for x in u))
