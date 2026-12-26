"summary over files: depth against the stored rounding, rise at the root from V by the flatter (a line: the conic's) bend; L/A cases for seg"
from g2 import *
T=collections.defaultdict(list); f=open(S+'/g3.cases','w'); meta=[]
for fn in sys.argv[1:]:
    lane=fn.split('.')[-3] if '37e' not in fn else fn.split('.')[-4]
    for c in pickle.load(open(fn,'rb')):
        if c[0]=='PANIC': print('PANIC',c); continue
        k,eps,sh,A,B,oh,ol,turn,x=c; V=(B[1],B[2]) if sh[1]=='0' else (B[3],B[4]); V=(mpf(V[0]),mpf(V[1]))
        q=[bend(s,float(par(s,V))) for s in(A,B)]; fl=min(q) or max(q)
        size=sum(max(s[7:9]) if s[0]=='E' else s[7] for s in(A,B) if s[0]!='L')+float(hypot(*V)); hu=size*2.**-53
        d,deep,far=x[-1]; T[eps,k].append((deep/hu,d*d*fl/2/eps,d,deep/eps,far/eps,c,lane))
        if 'E' not in k:
            f.write(f"{eps!r} {text(A)} {text(B)}\n"); meta.append((eps,k,sh,lane,deep/hu,d*d*fl/2/eps,d,deep/eps,far/eps,max(oh,-oh,ol,-ol)/eps,c))
pickle.dump(meta,open(S+'/g3.meta','wb'))
for (e,k),v in sorted(T.items()):
    deep=[y for y in v if y[0]>18]; big=[y for y in deep if y[1]>1]
    print(e,k,'n',len(v),'within 18 hu',len(v)-len(deep),'deeper',len(deep),'max rise/eps %.3g'%max([y[1] for y in deep],default=0),'max d %.3g m'%max([y[2] for y in deep],default=0),'max depth/eps %.3g'%max([y[3] for y in deep],default=0),'rise>1:',len(big))
    for y in sorted(big,key=lambda y:-y[0])[:2]: print('    ',['%.3g'%z for z in y[:5]],y[6],y[5][2],text(y[5][3]),'|',text(y[5][4]),'off/eps %.3g %.3g turn %.3g'%(y[5][5]/e,y[5][6]/e,y[5][7]))
