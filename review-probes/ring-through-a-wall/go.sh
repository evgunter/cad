# go.sh module filter tag [seconds]
(J=2 timeout ${4:-112} python3 run.py head $1 $2 > r2/h_$3.txt & J=2 timeout ${4:-112} python3 run.py base $1 $2 > r2/b_$3.txt; wait)
python3 - $3 <<'P'
import sys,json
def rd(p):
    o={}
    for l in open(p):
        n,_,r=l.partition(' ')
        try:o[n]=json.loads(r)
        except Exception:o[n]={'ERR':'CRASH '+r.strip()[-230:]}
    return o
t=sys.argv[1];H,B=rd(f'r2/h_{t}.txt'),rd(f'r2/b_{t}.txt')
c=dict(both=0,gain=0,LOST=0,neither=0)
for n in H.keys()&B.keys():
    h,b=H[n],B[n];he,be='ERR' in h,'ERR' in b
    k='neither' if he and be else 'gain' if be else 'LOST' if he else 'both';c[k]+=1
    if k=='LOST': print('LOST',n,h['ERR'][-260:])
    if he and (('CRASH' in h['ERR'] and 'empty result' not in h['ERR']) or 'kernel bug' in h['ERR'] or 'TIMEOUT' in h['ERR']): print('HBUG',n,h['ERR'][:330],'| base:',b.get('ERR','built')[:90])
    if not he:
        if h.get('ok') is not True or h.get('wt') is not True: print('INVALID',n,h.get('ok'),h.get('wt'),'| base',b.get('ok'),b.get('wt'),b.get('ERR','')[:60])
        if 'v' in h and abs(float(h['v'])-h['mv'])>.03*max(.05,abs(float(h['v']))) : print('MESHVOL',n,h['v'],h['mv'])
        if not be and 'v' in h and abs(float(h['v'])-float(b['v']))>2e-6*max(1,abs(float(b['v']))): print('VOL',n,h['v'],b['v'])
        if not be and h['cells'][0]>b['cells'][0]: print('MOREFACES',n,h['cells'],b['cells'])
        if not be and sum(h['ties'])>sum(b['ties']): print('MORETIES',n,h['ties'],b['ties'])
print(t,'head',len(H),'base',len(B),c)
P
