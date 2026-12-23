# count.py <deps dir> <crate root> <tag> [reps]: the sample, once with the ask counter, then <reps> times bare, in CPU seconds, one test at a time
import resource,csv,sys,subprocess,os,time,json,re,glob
S='/tmp/claude-0/s/804891962778/scratchpad/'; D,W,tag=sys.argv[1:4]; reps=int(sys.argv[4]) if len(sys.argv)>4 else 2
B={}
log=re.sub(r'\x1b\[[0-9;]*m','',open(S+f'build-{tag}.log').read())
for u,p in re.findall(r'Executable (?:unittests )?(\S+)(?: \S+)? \((\S+)\)',log): B.setdefault(p,None)
marks={'sweep::all':'germ_radial_hole::','topo::all':'contact9_side_codes::','mesh::all':'one_division::','step-import::all':'tier_gate::','editor-core::all':'seat7_sweep_lowering::','step-export::all':'m6_6_sense_gate::','stl::all':'a_mesh_that_bounds_no_region_is_not_written::'}
bins={}
for p in sorted(glob.glob(D+'/all-*'),key=os.path.getmtime):
    if os.access(p,os.X_OK) and not p.endswith('.d'):
        o='\n'+subprocess.run([p,'--list'],capture_output=True,text=True).stdout
        for n,m in marks.items():
            if '\n'+m in o: bins[n]=p
for n in ('mesh','topo','editor_core','sweep'):
    c=[p for p in sorted(glob.glob(D+f'/{n}-*'),key=os.path.getmtime) if os.access(p,os.X_OK) and not p.endswith('.d')]
    for p in c:
        if ': test' in subprocess.run([p,'--list'],capture_output=True,text=True).stdout: bins[n.replace('_','-')]=p
print(bins)
T=[r['test'] for r in csv.DictReader(open('/home/user/cad/probes/landing-census/time-sample.tsv'),delimiter='\t',quoting=csv.QUOTE_NONE)]
out=open(S+f'count-{tag}.jsonl','a')
for t in T:
    b,n=t.split(' ',1); q=[]; st=[]
    if b not in bins: out.write(json.dumps([t,['no binary'],[]])+'\n'); continue
    for i in ([1] if tag=='gate' else [0,1] if tag=='held' else range(reps+1)): # gate's asks are gate0's
        e=dict(os.environ,NEXTEST_TEST_NAME=n,NEXTEST_BINARY_ID=b,RUST_MIN_STACK='8388608')
        if i==0: e['CAD_COUNT_LOG']=S+f'asks-{tag}.tsv'
        cpu=lambda:sum(resource.getrusage(resource.RUSAGE_CHILDREN)[:2])
        s=cpu()
        try: r=subprocess.run([bins[b],'--exact',n],cwd=W+'/crates/'+b.split('::')[0],env=e,capture_output=True,text=True,timeout=900); st.append(r.returncode if '1 passed' in r.stdout or r.returncode else 'none')
        except subprocess.TimeoutExpired: st.append('timeout')
        q.append(round(cpu()-s,3))
    out.write(json.dumps([t,st,q])+'\n'); out.flush()
