import sys; sys.path.insert(0,'.'); sys.argv=['x']
from mut import *
def L(f): return {os.path.basename((a:=l.rstrip('\n').split('\t'))[1]):a for l in open('./'+f)}
B=L('g9.rv4-head.tsv')
def V(p): f=F(p); return np.array([f.vert(i) for i in f.r if f.kind(i)=="VERTEX_POINT"])
W=[]
for d in('c9','v9'):
    o,n=L(d+'.rv3-head.tsv'),L(d+'.rv4-head.tsv')
    for k in n:
        if n[k][0]=='OK'!=o[k][0]:
            b=k.split('-')[0]+'.step'; a,c=V(f'x/rv4-head-{d}/{k}.back'),V(f'x/rv4-head-g9/{b}.back')
            D=np.linalg.norm(a[:,None]-c[None],axis=2); digits=k.split('-')[1][1]
            W.append((D.min(1).max(),d,k,n[k][2]==B[b][2],abs(float(n[k][3])/float(B[b][3])-1),o[k][3][:150]))
W.sort(key=lambda w:-w[0])
for w in W[:60]: print('%.1e'%w[0],*w[1:4],'%.0e'%w[4],w[5][13:130])
