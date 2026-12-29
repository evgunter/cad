import random,sys
R=random.Random(int(sys.argv[1])); n=int(sys.argv[2]); I=R.randint
for i in range(n):
    t=R.choice([1,2]); k=R.choice('PPCQ'); ops=[]
    if k=='P':
        ops=["+box 0 40 0 40 0 10"]
        for _ in range(I(1,3)):
            x,y=R.choice([(I(-2,6),I(5,30)),(I(5,30),I(-2,6))])
            w,h=I(5,9),I(5,9); ops.append(R.choice([f"+box {x} {x+w} {y} {y+h} 0 {I(18,30)}",f"+cylz {x+4} {y+4} 0 {I(3,5)} 0 {I(18,30)} {R.choice([0,30,77])}"]))
        for _ in range(I(0,3)):
            x,y=I(3,33),I(3,33); ops.append(R.choice([f"-box {x} {x+I(2,5)} {y} {y+I(2,5)} -1 11",f"-cylz {x} {y} 0 {I(1,3)} -1 11 {R.choice([0,30,77])}"]))
        p="39,39,10"
    elif k=='C':
        w=I(12,26); ops=["+box 0 50 0 12 0 22",f"+box 0 {I(8,12)} 0 30 0 22",f"+box {50-I(6,12)} 50 0 {R.choice([13,14,16,30])} 0 22"]
        if R.random()<.3: ops.append(f"+box {I(13,16)} {I(17,19)} 0 30 0 22")
        for _ in range(I(0,2)):
            x,z=I(13,34),I(3,15); ops.append(R.choice([f"-box {x} {x+I(2,5)} -1 13 {z} {z+I(2,5)}",f"-cyly {x} 0 {z} {I(1,3)} -1 13 0"]))
        p=f"{I(20,36)}.37,12,21.63"
    else:
        ops=["+box 0 50 0 40 0 30",f"-box 10 {I(24,40)} 8 {I(18,32)} 12 31"]
        for _ in range(I(1,3)):
            x,y=I(10,30),I(8,22); ops.append(R.choice([f"-box {x} {x+I(2,5)} {y} {y+I(2,5)} -1 13",f"-cylz {x+2} {y+2} 0 {I(1,3)} -1 13 {R.choice([0,30,77])}"]))
        p="10.21,8.17,12"
    for q in ("","-","+","h"):
        u={"":t,"-":t*.97,"+":t*1.03,"h":t*.45}[q]
        print(f"g{sys.argv[1]}-{i}{q} ; {u} ; {p} ; {' ; '.join(ops)} =")
