import random,math
random.seed(77)
r=lambda a,b: round(random.uniform(a,b),2)
for i in range(420):
    t=random.choice([0.7,1.1,1.6])
    disc=random.random()<0.5
    if disc:
        R=r(16,22); base=f"+cylz 0 0 0 {R} 0 10 {r(0,90)}"; hb=f"+cylz 0 0 0 {R-t:.4f} {t} 10"
    else:
        R=20; base="+box -20 20 -20 20 0 10"; hb=f"+box {-20+t} {20-t} {-20+t} {20-t} {t} 10"
    ops=[base]; hol=[hb]; n=random.choice([1,1,2,2,3]); a0=random.uniform(0,360)
    for k in range(n):
        a=math.radians(a0+k*360/n+random.uniform(-20,20)); H=r(22,30)
        if random.random()<0.6:
            q=r(4,9); d=R+random.uniform(-0.8,0.8)*q; x,y=round(d*math.cos(a),2),round(d*math.sin(a),2)
            ops.append(f"+cylz {x} {y} 0 {q} 0 {H} {r(0,180)}"); hol.append(f"+cylz {x} {y} 0 {q-t:.4f} {t} {H-t:.4f}")
        else:
            w,h=r(4,9),r(4,9); d=R; x,y=round(d*math.cos(a),2),round(d*math.sin(a),2)
            # a turned box
            b=random.uniform(0,math.pi); c,s=math.cos(b),math.sin(b)
            def pr(w,h): return " ".join(f"{x+u*w*c-v*h*s:.6f},{y+u*w*s+v*h*c:.6f}" for u,v in((-1,-1),(1,-1),(1,1),(-1,1)))
            ops.append(f"+prism 0 {H} {pr(w,h)}"); hol.append(f"+prism {t} {H-t:.4f} {pr(w-t,h-t)}")
    print(f"m{i} ; {t} ; 0,0,10 ; {' ; '.join(ops)} = {' ; '.join(hol)}")
