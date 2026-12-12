# Follow the anchor recourse (anchor_at_least) on nested small-rho legs: re-author the outgoing anchor at the told distance.
import sys, json, re, struct, subprocess, math
sys.path.insert(0,'.')
from gen import design, K
hx=lambda x: struct.pack('>d', x).hex(); fx=lambda s: struct.unpack('>d', bytes.fromhex(s))[0]
BIN='/home/user/review-target/release/examples/zz_battery'
def run(line, e):
    return subprocess.run([BIN], input=line+'\n', capture_output=True, text=True, env={'CAD_TOLERANCE_EPS': e, 'VERBOSE': '1'}).stdout
res=[]
for e in ('1e-9','1e-12','1e-6'):
    eps=float(e)
    for r in (1.0, 100.0):
        for rho in (0.1*r, 1e-3*r, 1e-5*r, 300*K*eps, 30*K*eps, 3*K*eps):
            for over in (0.2, 1e-3, 30*K*eps):   # the anchor stands this far BEFORE the joint: an overrun
                R=r+rho
                d=dict(tin='O', vin=1.5*r, tout='N', vout=rho, sigma=1, r=r, a1=0.4, da=1.7, run_in=0.3*r, run_out=-over*R if over<1 else -over, phi=0.3, tx=0.1, ty=0.2, frame='A', fam='follow', vary='out')
                line,o=design(d); out=run(line,e)
                first=out.split('\n')[0]
                if 'AnchorOutside' not in first: res.append((e,r,rho,over,'not an overrun: '+first[:40])); continue
                dbg=out.split('\n')[2]
                # the outgoing leg's payload is the second LegFit
                legs=re.findall(r'anchor_at_least: Told\(Quantity \{ held: Offered \{ bound: Some\(([^)]*)\), side: AtLeast, edge: Some\(([^)]*)\)', dbg)
                at=re.search(r'at: Point2 \{ x: ([^,]*), y: ([^ ]*) \}', dbg)
                if len(legs)<2 or not at: res.append((e,r,rho,over,'unparsed')); continue
                bound,edge=float(legs[1][0]),float(legs[1][1]); cx,cy=float(at.group(1)),float(at.group(2))
                t=line.split(); O=(fx(t[7]),fx(t[8])); w=1 if t[9]=='1' else -1
                Rc=math.hypot(cx-O[0],cy-O[1]); ca=math.atan2(cy-O[1],cx-O[0])
                outs=[]
                for name,dist in (('bound',bound),('mid',0.5*(bound+edge)),('edge',edge)):
                    a=ca+w*dist/Rc; nx=(O[0]+Rc*math.cos(a),O[1]+Rc*math.sin(a))
                    t2=t[:10]+[hx(nx[0]),hx(nx[1])]
                    o2=run(' '.join(t2),e).split('\n')[0]
                    outs.append(name+': '+(' '.join(o2.split()[:2]) if o2.startswith('OK') else o2[:44]))
                res.append((e,r,rho,over,' | '.join(outs)))
import collections
c=collections.Counter()
for row in res:
    print('eps %s r=%g rho=%.3g overrun=%.3g -> %s'%row)
