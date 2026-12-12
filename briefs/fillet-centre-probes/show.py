import json, sys, subprocess, struct
st, e = sys.argv[1], sys.argv[2]
L=open('%s_%s.jsonl'%(st,e)).read().split('\n'); Bd=open('%s_%s.bodies'%(st,e)).read().split('\n')
K=10; eps=float(e)
for i in map(int, sys.argv[3:]):
    j=json.loads(L[i]); d=j['d']; o=j['o']
    print('#', st, e, i, {k:(round(d[k],12) if isinstance(d[k],float) else d[k]) for k in ('tin','vin','tout','vout','sigma','r','da','run_in','run_out','tx','ty')})
    s=''
    for nm in ('in','out'):
        if o.get('centre') is None: s='no real centre'; break
        run=o['run_'+nm]
        if d['t'+nm]=='N':
            R,rho=o['R_'+nm],o['rho_'+nm]; s+=' %s: rho=%.3geps R/rho=%.3g run=%.4geps headmargin=%.4geps offcircle=%.3geps;'%(nm,rho/eps,R/rho,run/eps,run*rho/R/eps,o['anchor_off_fillet_'+nm]/eps)
        else: s+=' %s(%s): run=%.4geps;'%(nm,d['t'+nm],run/eps)
    print('   exact:',s)
    for w,b in (('head','/home/user/review-target/release/examples/zz_battery'),('base','/home/user/review-target-base/release/examples/zz_battery')):
        out=subprocess.run([b],input=Bd[i]+'\n',capture_output=True,text=True,env={'CAD_TOLERANCE_EPS':e,'VERBOSE':'1'}).stdout.split('\n')
        t=out[0].split()
        if t[0]=='OK':
            print('   %s: OK %s %s'%(w,t[1],out[0].split('|')[-1]))
        else: print('   %s: %s\n        %s'%(w,out[0],out[1][:420] if len(out)>1 else ''))
