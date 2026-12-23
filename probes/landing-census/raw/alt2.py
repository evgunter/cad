import json,sys,os,subprocess,resource,random
S='/tmp/claude-0/s/804891962778/scratchpad/'; src=open(S+'count.py').read().split("T=[r['test']")[0]
B={}
for tag,w in(('gate','gate'),('m2','pr')):
    sys.argv=['x',f'/home/user/census-target-{w}/debug/deps',f'/home/user/census-{w}',tag]; g={}; exec(src,g); B[tag]=(g['bins'],g['W'])
g0={json.loads(l)[0]:json.loads(l) for l in open(S+'count-gate0.jsonl')}; m={json.loads(l)[0]:json.loads(l) for l in open(S+'count-m2.jsonl')}
R=sorted((t for t in m if m[t][2]),key=lambda t:m[t][2][0]/g0[t][2][0]); D={json.loads(l)[0] for l in open(S+'alt.jsonl')}; T=[t for t in R if t not in D]; random.seed(1); random.shuffle(T)
cpu=lambda:sum(resource.getrusage(resource.RUSAGE_CHILDREN)[:2]); out=open(S+'alt2.jsonl','w')
out_n=[]
for t in T:
    b,n=t.split(' ',1); q={'gate':[],'m2':[]}
    for i in range(1):
        for tag in(('gate','m2') if len(out_n)%2==0 else ('m2','gate')):
            bins,W=B[tag]; s=cpu(); subprocess.run([bins[b],'--exact',n],cwd=W+'/crates/'+b.split('::')[0],env=dict(os.environ,NEXTEST_TEST_NAME=n,RUST_MIN_STACK='8388608'),capture_output=True); q[tag].append(round(cpu()-s,2))
    out_n.append(1); out.write(json.dumps([t,q])+'\n'); out.flush()
