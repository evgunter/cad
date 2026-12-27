import subprocess,sys,re,os
name,binp,cwd,filt,muts,to=sys.argv[1:7]
for m in muts.split(','):
    e=dict(os.environ,W5_MUT=m)
    try: r=subprocess.run([binp]+filt.split()+['--test-threads','3'],cwd=cwd,env=e,capture_output=True,text=True,timeout=int(to)); o=r.stdout
    except subprocess.TimeoutExpired as x: o=(x.stdout or b'').decode()+' TIMEOUT'
    f=re.findall(r'^test (\S+).* \.\.\. FAILED',o,re.M); k=re.findall(r'(\d+) passed; (\d+) failed',o)
    print(name,m,k,'TIMEOUT' if 'TIMEOUT' in o[-9:] else '',[x.split('::')[-1] for x in f][:9],flush=True)
