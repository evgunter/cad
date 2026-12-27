"""A file written before the three units, forged from one written now."""
import sys, json, copy
from pncad import *
Y=Pose2Def.moved("y")
d=Doc(); s=d.insert(Node.polygon([(x*mm,y*mm) for x,y in ((4.5,-.5),(5.5,-.5),(5.5,.5),(4.5,.5))]))
w=d.insert(Node.sweep(s,SweepMotion.screw(ScrewStance.beside(Y),2*mm,.25)))
c=d.place(d.output(w,0),d.world)
t=d.save(); head,body=t.split('\n',1); j=json.loads(body)
if len(sys.argv)>1: print(json.dumps(j,indent=1)[:9000]); sys.exit()
def walk(o,f,path=()):
    if isinstance(o,dict):
        f(o,path); [walk(v,f,path+(k,)) for k,v in list(o.items())]
    elif isinstance(o,list): [walk(v,f,path+(i,)) for i,v in enumerate(o)]
def say(what,j):
    try: load(head+'\n'+json.dumps(j,indent=2)); print(what,"LOADS")
    except Exception as e: print(what,"->",type(e).__name__,str(e)[:700],"\n")
say("as written",j)
def turns(o,p):
    if "extent" in o: v=o.pop("extent"); o["turns"]=v["Turns"]
a=copy.deepcopy(j); walk(a,turns); say("turns field alone",a)
def ports(j):
    """The screw's axis row dropped and its space moved to port 1."""
    sweeps=[]; 
    walk(j,lambda o,p: sweeps.extend(k for k,v in o.items() if isinstance(v,dict) and "Sweep" in v))
    def f(o,p):
        for k,v in list(o.items()):
            q=v.get("def",{}).get("Output") if isinstance(v,dict) and isinstance(v.get("def"),dict) else None
            if q and q["node"] in sweeps:
                if q["port"]==1: del o[k]
                elif q["port"]==2: q["port"]=1
    walk(j,f); return j
b=ports(copy.deepcopy(j)); say("old ports, new extent (a file of a build between)",b)
walk(b,turns); say("the old file: turns, and two outputs",b)
