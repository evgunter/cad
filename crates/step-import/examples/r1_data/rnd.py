import random
random.seed(20261226)
out=[]
r=lambda a,b: round(random.uniform(a,b),2)
for i in range(1400):
    base=random.choice(["box","cyl","turnp","turnf","round"])
    if base=="box": ops=[f"+box 0 {r(20,40)} 0 {r(20,40)} 0 {r(12,30)}"]
    elif base=="cyl": ops=[f"+cylz 15 15 0 {r(10,18)} 0 {r(12,30)} {r(0,90)}"]
    elif base=="round":
        b=r(0.2,1); ops=[f"+prism 0 {r(12,30)} 0,0 {r(28,40)},0,{b} {r(28,40)},{r(20,30)} 0,{r(20,30)}"]
    else:
        a,b_,h1,h2=r(14,20),r(6,12),r(8,14),r(22,34)
        prof=random.choice([f"0,0 {a},0 {a},{h1} {b_},{h1} {b_},{h2} 0,{h2}",f"0,0 {a},0 {b_},{h2} 0,{h2}",f"3,0 {a},0 {a},{h2} 3,{h2}",f"0,0 {b_},0 {a},{h1} {a},{h2} 0,{h2}"])
        ops=[f"+turn {360 if base=='turnf' else random.choice([90,180,250])} {prof}"]
    for _ in range(random.randint(0,2)):
        k=random.choice(["box","cylz","cylx"]); s=random.choice("+-")
        if k=="box":
            x,y,z=r(-2,25),r(-2,25),r(-2,18); ops.append(f"{s}box {x} {round(x+r(5,20),2)} {y} {round(y+r(5,20),2)} {z} {round(z+r(5,25),2)}")
        elif k=="cylz":
            z=r(-3,15); ops.append(f"{s}cylz {r(3,28)} {r(3,28)} 0 {r(2,7)} {z} {round(z+r(8,30),2)} {r(0,90)}")
        else:
            z=r(-3,15); ops.append(f"{s}cylx 0 {r(3,28)} {r(3,20)} {r(2,6)} {z} {round(z+r(8,35),2)} {r(0,90)}")
    p=lambda:f"{r(-5,40)},{r(-5,40)},{r(-22,32)}"
    pts=p() if random.random()<0.75 else p()+" "+p()
    out.append(f"r{i} ; {random.choice([0.6,1,1.5])} ; {pts} ; {' ; '.join(ops)} =")
print("\n".join(out))
