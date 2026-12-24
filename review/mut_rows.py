import re,subprocess,os
src=open('/tmp/claude-0/s/mut.py').read(); i=src.index('M=['); j=src.index('\n]\n',i)+3
ns={}; exec(src[i:j],ns)
R='/home/user/cad/crates/profile/src/'
keep={}
for n,f,a,b in ns['M']:
    if n in ('no landing/ends','t at the joint arm','taken 2g','path takes no joints'):
        p=R+f; s=open(p).read(); keep.setdefault(p,s); assert s.count(a)==1,n; open(p,'w').write(s.replace(a,b))
env=dict(os.environ,CARGO_INCREMENTAL='0',CARGO_TARGET_DIR='/home/user/target-g8')
try:
    for c in ['-p profile -p sweep --test review_10743_rows','-p editor-core --test review_10743_path']:
        r=subprocess.run('cargo nextest run --offline --profile ci '+c+' --no-fail-fast 2>&1',shell=True,cwd='/home/user/cad',env=env,capture_output=True,text=True).stdout
        print(c,[l.strip() for l in r.splitlines() if 'Summary' in l or l.startswith('error') or 'FAIL' in l],flush=True)
finally:
    for p,s in keep.items(): open(p,'w').write(s)
