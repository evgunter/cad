out=[]
def L(n,t,pts,ops,hol): out.append(f"{n} ; {t} ; {pts} ; {' ; '.join(ops)} = {' ; '.join(hol)}")
for t in (1,2):
    step=["+turn 180 0,0 20,0 20,10 10,10 10,40 0,40"]
    hs=[f"+turn 360 0,{t} {20-t},{t} {20-t},{10-t} 10,{10-t} 10,{40-t} 0,{40-t}",f"&box -50 50 -50 50 -50 {-t}"]
    L("halfstep",t,"0,30,-10",step,hs)
    for k in (0.5,1.5,3):
        L(f"halfstep-slot-{k}",t,"0,30,-10",step+[f"-box -3 3 {10+k} {18+k} -30 10"],hs+[f"-box {-3-t} {3+t} {10+k-t} {18+k+t} -50 50"])
        # slot to one side, no seam near
        L(f"halfstep-side-slot-{k}",t,"0,30,-10",step+[f"-box 4 7 {10+k} {18+k} -30 10"],hs+[f"-box {4-t} {7+t} {10+k-t} {18+k+t} -50 50"])
        # slot close to the end that goes down
    tee=["+cyly 0 0 0 20 -40 40","+cylx 0 0 0 8 0 45","&box -50 50 -50 50 -50 0"]
    ht=[f"+cyly 0 0 0 20 {-40+t} {40-t}",f"+cylx 0 0 0 {8-t} 0 {45-t}",f"&box -50 50 -50 50 -50 {-t}"]
    L("halftee",t,"-14,30,-14 14,30,-14",tee,ht)
    seg=["+cylz 0 0 0 20 0 30","-box -50 5 -50 50 10 50"]
    hseg=[f"+cylz 0 0 0 {20-t} {t} {30-t}",f"-box -50 {5+t} -50 50 10 50"]
    L("segment",t,"-5,0,10",seg,hseg)
    for c in (15,18,13):
        L(f"tworods-{c}",t,"-5,0,10",["+cylz 0 0 0 20 0 10",f"+cylz {c} 0 0 8 0 30"],[f"+cylz 0 0 0 {20-t} {t} 10",f"+cylz {c} 0 0 {8-t} {t} {30-t}"])
    L("boss-near-edge",t,"-5,0,10",["+cylz 0 0 0 20 0 10","+cylz 11 0 0 8 0 30"],[f"+cylz 0 0 0 {20-t} {t} 10",f"+cylz 11 0 0 {8-t} {t} {30-t}"])
    for c in (6.5,5.7,4.5,2):
        L(f"cbore-ecc-{c}",t,"-8,0,20" ,["+box -30 30 -20 20 0 30","-cylz 0 0 0 10 20 40",f"-cylz {c} 0 0 3 -5 35"],[f"+box {-30+t} {30-t} {-20+t} {20-t} {t} {30-t}",f"-cylz 0 0 0 {10+t} 20 40",f"-cylz {c} 0 0 {3+t} -5 35"])
    L("cone",t,"0,10,-15",["+turn 180 0,0 20,0 10,20 10,40 0,40"],[f"+turn 360 0,{t} {20-t/2},{t} {10-t},{20+2*t} {10-t},{40-t} 0,{40-t}",f"&box -50 50 -50 50 -50 {-t}"])
    L("fullstep",t,"0,30,-10",["+turn 360 0,0 20,0 20,10 10,10 10,40 0,40"],hs[:1])
    tow=[(5,12),(20,27),(35,42),(50,57)]
    L("towers",t,"30,30,10",["+box 0 62 0 40 0 10"]+[f"+box {a} {b} 0 8 0 30" for a,b in tow],[f"+box {t} {62-t} {t} {40-t} {t} 10"]+[f"+box {a+t} {b-t} {t} {8-t} {t} {30-t}" for a,b in tow])
    # a tower whose wall runs almost along the plate's edge
    L("shallow",t,"30,30,10",["+box 0 60 0 40 0 10","+prism 0 30 60,0 60,8 0,7.0"+" 0,0"],[f"+box {t} {60-t} {t} {40-t} {t} 10",f"+prism {t} {30-t} {60-t},{t} {60-t},{8-t-0.0} {t},{7-t} {t},{t}"])
    L("ell+end",t,"30,15,10 7,40,10",["+box 0 40 0 15 0 20","+box 0 15 0 40 0 20"],[f"+box {t} {40-t} {t} 15 {t} {20-t}",f"+box {t} {15-t} {t} 40 {t} {20-t}"])
    L("ell-hole",t,"38,15,10",["+box 0 40 0 15 0 20","+box 0 15 0 40 0 20","-cyly 21 0 10 5 -5 20"],[f"+box {t} {40-t} {t} 15 {t} {20-t}",f"+box {t} {15-t} {t} {40-t} {t} {20-t}",f"-cyly 21 0 10 {5+t} -5 20"])
    L("ell-hole-arc-under",t,"38,15,10",["+box 0 40 0 15 0 20","+box 0 15 0 40 0 20","-cyly 20.5 0 10 5 -5 20"],[f"+box {t} {40-t} {t} 15 {t} {20-t}",f"+box {t} {15-t} {t} {40-t} {t} {20-t}",f"-cyly 20.5 0 10 {5+t} -5 20"])
print("\n".join(out))
