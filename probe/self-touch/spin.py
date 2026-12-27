import subprocess,os,re,collections,sys
env=dict(os.environ,RUNDUMP='1')
def run(seed):
    p=subprocess.run(['./bin-mu2/hunt','spin',str(seed),str(seed+1)],capture_output=True,text=True,env=env)
    link=[l for l in p.stdout.splitlines() if l.startswith('LINK')]
    if not link: return None
    n=int(link[0].split()[3])
    # first op only: union dumps until arcs lines end of it
    ops=[];cur=None
    for l in p.stderr.splitlines():
        if not l.startswith('DUMP'): continue
        if ' arcs ' in l: cur['arcs'].append(l); continue
        if cur is None or cur['arcs']: cur={'pairs':[],'arcs':[]}; ops.append(cur)
        cur['pairs'].append(l)
    return n,ops
if __name__=='__main__':
    for s in map(int,sys.argv[1:]):
        r=run(s)
        if r: print(s,r[0]); [print('  ',l[:700]) for l in r[1][0]['pairs']+r[1][0]['arcs']] if r[1] else 0
