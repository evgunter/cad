from p4 import *
os.environ["W"]="600"
D={s[0]:s for s in SCENES}; big=S(-3,-3,7,6)
for n in ("post over edge","rounded alike","disc cross"):
    _,a,b,at=D[n]
    doc=Doc("c"); T=ext(doc,big,.8); A=ext(doc,a,1); B=ext(doc,b,.5); sp=doc.space(T)
    qa=placed(doc,A,slid(0,0,-.5),sp); qb=placed(doc,B,slid(at[0],at[1],.5),sp)
    u=doc.insert(Node.union([doc.output(qa),doc.output(qb)])); c=doc.insert(Node.subtract(T,doc.output(u)))
    try: print(n,"union first:",vol(evaluate(doc),c))
    except Exception as e: print(n,"union first:",str(e)[:500])
print("-- all families refused by the fuse; seat in, and seat outside (upper only)")
D["the row's own SEATS[2]"]=("",S(0,0,10,1),loop([(.5,0),(1,0),(1,9),(0,9),(0,.5,math.sqrt(2)-1)]),(0,0))
big=S(-3,-3,12,12)
for n in ("rounded alike","rounded on square","one corner alike","one corner on square","disc alike","keyhole: slot on bore tangent","slot flush in square","slot on slot shorter","rounded block flush one side","the row's own SEATS[2]"):
    _,a,b,at=D[n]
    for zt,ht in ((-.5,.8),(-1.2,.25)):
        doc=Doc("c"); T=ext(doc,big,ht); A=ext(doc,a,1); B=ext(doc,b,.5); sp=doc.space(T)
        qa=placed(doc,A,slid(0,0,zt),sp); qb=placed(doc,B,slid(at[0],at[1],zt+1),sp)
        c=doc.insert(Node.subtract(T,doc.output(doc.insert(Node.union([doc.output(qa),doc.output(qb)])))))
        try: r="%.6f"%vol(evaluate(doc),c)
        except Exception as e: r=str(e)[:200]
        t=shot("cut",a,b,at,big,zt,ht); os.environ["R2_FAULT"]="noseats"; mn=shot("cut",a,b,at,big,zt,ht); os.environ["R2_FAULT"]=""
        print(f"{n:32s} {zt} union first: {r} | one at a time: {shot('cut',a,b,at,big,zt,ht,True)[:60]} | as one tool: {t[:12]} | main-like: {mn[:12]}",flush=True)
