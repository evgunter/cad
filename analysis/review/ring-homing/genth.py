"""genth.py: slivers on the seam: two on one face, a seam cut twice, hairs off it, both poles, ball, torus, pipe, rod, cone"""
import itertools
exec(open('/home/user/genw.py').read().split('if __name__')[0])
f=open('/home/user/s/th.txt','w'); n=0
def emit(tag,k,holes,ts):
    global n
    H=sum(shared(k,h) for h in holes); V=own(k)-H; X=sum(shared(k,t) for t in ts); T=sum(tv(t) for t in ts)
    f.write(f"{tag}{n}; {k}; 0; {' '.join(holes)}; {'+'.join(ts)}; D I U E; {V:.9f}; D={V-X:.9f} I={X:.9f} U={V+T-X:.9f} E={T-X:.9f}; 0\n"); n+=1
hs={'sphere':['w:42,48,1.5,1.55','w:120,150,0.9,1.0','w:-12,-6,0.95,1.05','w:25,40,1.62,1.7'],'torus':['w:42,48,1.1,1.2','w:120,150,0.9,1.0','w:-12,-6,0.95,1.05'],'pipe:0.55':['w:42,48,1.1,1.2','w:120,150,0.9,1.0','w:-12,-6,0.95,1.05'],'rod':['w:42,48,1.1,1.2','w:-12,-6,0.95,1.05'],'cone':['w:42,48,1.1,1.2','w:-12,-6,0.95,1.05']}
for k,H in hs.items():
    for h in H:
        # two slivers in one tool: same side, opposite sides, one inside the other's reach
        for a,b in (('w:0,20,0.5,0.7','w:0,20,1.3,1.45'),('w:0,20,0.5,0.7','w:-20,0,1.3,1.45'),('w:0,5,0.4,0.6','w:0,90,0.72,0.85'),('w:0,20,0.3,0.5','w:-3,3,1.3,1.4')): emit('two',k,[h],[a,b])
        # seam cut twice: the first cut is a hole of the wall
        for a,b in (('w:0,20,0.5,0.7','w:0,20,1.3,1.45'),('w:0,20,0.5,0.7','w:-20,0,1.3,1.45'),('w:0,20,0.5,0.7','w:0,20,0.7001,0.85'),('w:-3,3,0.4,0.6','w:0,20,1.3,1.4')): emit('twice',k,[h,a],[b])
        # a hair off the seam
        for d in (1e-12,3e-10,3e-9,1e-7,1e-5): emit('hair',k,[h],[f'w:{d:.13f},20,0.7,0.85'])
        # thin wedges
        for t in ('w:0,20,0.7,0.7001','w:0,0.01,0.7,0.85','w:0,170,0.7,0.85'): emit('slim',k,[h],[t])
    if k=='sphere':
        # wedges past one pole or both
        for h in H[:2]:
            for t in ('w:0,20,-1,0.5','w:0,20,1.7,3','w:0,20,-1,3','w:0,20,0.0001,0.4','w:0,20,-1,1.9999'): emit('pole',k,[h],[t])
f.close(); print(n)
