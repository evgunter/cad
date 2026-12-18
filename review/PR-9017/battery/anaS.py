import sys, json, collections, math
e=sys.argv[1]; sys.argv=[sys.argv[0], e, 'S_'+e, 'y']
exec(open('anaD.py').read().split("J = [json.loads")[0])
J=[json.loads(l) for l in open('S_%s.jsonl'%e)]; Bd=open('S_%s.bodies'%e).read().split('\n'); X=open('S_%s.y'%e).read().split('\n')
mis=collections.Counter(); ok=0; ex={}
for i,j in enumerate(J):
    d,o=j['d'],j['o']
    if not o or not o.get('centre'): continue
    t=X[i].split(); v='OK '+t[1] if t[0]=='OK' else t[1]
    if not (v.startswith('OK') or v=='ESC:fillet_leg_fit' or 'AnchorOutside' in v): continue
    E=exact(Bd[i],d,o)
    if E is None: continue
    if t[0]=='OK':
        import struct
        seg=X[i].split('|')[1].split(); q=0; found=False
        while q<len(seg):
            if seg[q]=='L': q+=1; continue
            c=(ff(seg[q+1]),ff(seg[q+2])); rad=ff(seg[q+3]); q+=4
            if rad==d['r'] and math.hypot(c[0]-o['centre'][0],c[1]-o['centre'][1])<max(0.3*E['spread'],1e3*eps): found=True
        if not found: continue
    cl=[]; near=False
    for L in E['legs']:
        m=L['m']
        cl.append('Z' if abs(m)<=eps else ('P' if m>=K*eps else ('N' if m<=-K*eps else 'E')))
        if any(abs(abs(m)-b)<0.25*b for b in (eps,K*eps)): near=True
    want='ESC:fillet_leg_fit' if 'E' in cl else ('AnchorOutside' if 'N' in cl else 'OK %d'%(2+cl.count('P')))
    got='AnchorOutside' if 'AnchorOutside' in v else v
    if got==want: ok+=1
    else:
        key=('near a band edge' if near else 'OUTSIDE', 'da=%.5g'%d['da'], d['fam'].split()[1], want,got); mis[key]+=1; ex.setdefault(key,i)
print('eps',e,': fit verdicts agreeing with the exact pointwise margin:',ok,'; disagreeing:',sum(mis.values()))
for k,c in sorted(mis.items(), key=lambda x:(x[0][0]!='OUTSIDE',-x[1]))[:14]: print('   ',c,k,'e.g. body',ex[k])
