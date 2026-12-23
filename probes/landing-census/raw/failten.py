import sys,resource,subprocess,os,json,re
S='/tmp/claude-0/s/804891962778/scratchpad/'; tag=sys.argv[1]
src=open(S+'count.py').read(); sys.argv=['x',f'/home/user/census-target-{dict(m2="pr").get(tag,tag)}/debug/deps',f'/home/user/census-{dict(m2="pr").get(tag,tag)}',tag]
exec(src.split("T=[r['test']")[0])
out=open(S+f'failten-{tag}.jsonl','a'); cpu=lambda:sum(resource.getrusage(resource.RUSAGE_CHILDREN)[:2])
for t in open(S+'failten.txt').read().split('\n'):
    if not t: continue
    b,n=t.split(' ',1)
    if b not in bins: out.write(json.dumps([t,'NOBIN',0,''])+'\n'); out.flush(); continue
    s=cpu(); e=dict(os.environ,NEXTEST_TEST_NAME=n,NEXTEST_BINARY_ID=b,RUST_MIN_STACK='8388608',CAD_COUNT_LOG=S+f'failasks-{tag}.tsv')
    try: r=subprocess.run([bins[b],'--exact',n],cwd=W+'/crates/'+b.split('::')[0],env=e,capture_output=True,text=True,timeout=3600); st='PASS' if '1 passed' in r.stdout else 'FAIL'; o=r.stdout+r.stderr
    except subprocess.TimeoutExpired: st,o='TIMEOUT',''
    m=re.search(r'panicked at.*',o,re.S); out.write(json.dumps([t,st,round(cpu()-s,1),m[0][:1500] if m and st!='PASS' else ''])+'\n'); out.flush()
