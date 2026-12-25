from finer import *
def go(nm,p,q,ns,w,size,loop,target,exes=('main','new')):
    ku,kv,pts,wu=wall(p,q,ns,w); pts=[[tuple(size*x for x in c) for c in r] for r in pts]
    ps=[(e,subprocess.Popen([S+'/ask_'+e],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)) for e in exes]
    for e,P in ps: P.stdin.write(line(nm+'-'+e,(p,q),ku,kv,pts,wu,[loop],0.0,target,98,64000000)+"\n"); P.stdin.close()
    for e,P in ps: print(P.stdout.read(),end='',flush=True)
level=[(0.1,.2,.9,.2),(.9,.2,.9,.8),(.9,.8,.1,.8),(.1,.8,.1,.2)]
tilt=[(0.1,.2,.9,.2),(.9,.2,.9,.8),(.9,.8,.1,.7),(.1,.7,.1,.2)]
if __name__=='__main__':
    go('deg4-size100-1.4e-9',4,2,1,1,100.0,level,14029)
    go('spans40-tilt',2,2,40,1,1.0,tilt,10**7)
