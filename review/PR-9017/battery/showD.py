import json, sys, subprocess, struct, math
sys.argv=[sys.argv[0]]+sys.argv[1:]
eps=sys.argv[1]; stem=sys.argv[2]; which=sys.argv[3]; key=sys.argv[4]; n=int(sys.argv[5]) if len(sys.argv)>5 else 5
sys.argv=[sys.argv[0],eps,stem,which]
import importlib.util
src=open('anaD.py').read().split("J = [json.loads")[0]
exec(src)
D=json.load(open('%s.%s.delta.json'%(stem,which)))
J=[json.loads(l) for l in open(stem+'.jsonl')]; Bd=open(stem+'.bodies').read().split('\n')
bins={'y':'/home/user/review-target/release/examples/zz_battery','n':'/home/user/review-target-no/release/examples/zz_battery','b':'/home/user/review-target-base/release/examples/zz_battery'}
for k,ids in D.items():
    if key not in k: continue
    for i in ids[:n]:
        d,o=J[i]['d'],J[i]['o']; E=exact(Bd[i],d,o)
        print('#',i,{q:(round(d[q],9) if isinstance(d[q],float) else d[q]) for q in ('tin','vin','tout','vout','sigma','r','da','run_in','run_out')})
        if E: print('   sweep %.4f rad, cos(sweep/2) %.4g, spread %.4g; legs:'%(math.acos(max(-1,min(1,E['cos']))),E['coshalf'],E['spread']), [(('clear' if L['useclear'] else 'dist'),'m=%.4geps'%(L['m']/eps),'between=%.4geps'%(L['between']/eps),'far' if L['far'] else '') for L in E['legs']])
        for w in (which,'b'):
            out=subprocess.run([bins[w]],input=Bd[i]+'\n',capture_output=True,text=True,env={'CAD_TOLERANCE_EPS':sys.argv[1],'VERBOSE':'1'}).stdout.split('\n')
            print('   %s: %s %s'%(w,' '.join(out[0].split()[:2]) if out[0].startswith('OK') else out[0], (out[0].split('|')[-1] if out[0].startswith('OK') else out[1][:230])))
