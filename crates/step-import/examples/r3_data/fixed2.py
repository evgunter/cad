o=[]
def L(n,t,pts,ops,hol=''): o.append(f"{n} ; {t} ; {pts} ; {ops} = {hol}")
# a flanged tube opened at its narrow wall, all of the way round; with through holes
for n,p,q in (("flanged","4,0 20,0 20,10 10,10 10,40 4,40","5,1 19,1 19,9 10,9 10,39 5,39"),("bobbin","4,0 20,0 20,10 10,10 10,40 20,40 20,50 4,50","5,1 19,1 19,9 10,9 10,41 19,41 19,49 5,49"),("neck","4,0 10,0 10,40 4,40","5,1 10,1 10,39 5,39")):
    L(n,1,"0,30,-10",f"+turn 360 {p}",f"+turn 360 {q}")
    for y in (11.5,20,25): 
        L(f"{n}-hole{y}",1,"0,30,-10",f"+turn 360 {p} ; -box -40 40 {y} {y+5} -2 2",f"+turn 360 {q} ; -box -40 40 {y-1} {y+6} -3 3")
        L(f"{n}-one-hole{y}",1,"0,30,-10",f"+turn 360 {p} ; -box 0 40 {y} {y+5} -2 2",f"+turn 360 {q} ; -box 0 40 {y-1} {y+6} -3 3")
    L(f"{n}-two",1,"0,30,-10",f"+turn 360 {p} ; -box -40 40 20 25 -2 2 ; -box -40 40 29 34 -2 2",f"+turn 360 {q} ; -box -40 40 19 26 -3 3 ; -box -40 40 28 35 -3 3")
import math
# tilted risers on a plate, the tower's box moved in along its own axes
for g in (10,30,-10,-30,41):
  for h in (0,1):
    L(f"tilt{g}-{h}",1.5,"47,3,10",f"+box 0 50 0 25 0 10 ; +box@y,{g},25,0,5 20 30 {0 if h==0 else 5} 20 5 40",f"+box 1.5 48.5 1.5 23.5 1.5 10 ; +box@y,{g},25,0,5 21.5 28.5 {1.5 if h==0 else 6.5} 18.5 5 38.5")
    L(f"tiltx{g}-{h}",1.5,"47,3,10",f"+box 0 50 0 25 0 10 ; +box@y,{g},25,0,5 20 30 {-3 if h==0 else 0.7} 20 5 40",f"+box 1.5 48.5 1.5 23.5 1.5 10 ; +box@y,{g},25,0,5 21.5 28.5 {-1.5 if h==0 else 2.2} 18.5 5 38.5")
    # leaning round post across the plate's edge
    L(f"post{g}-{h}",1.5,"47,3,10",f"+box 0 50 0 25 0 10 ; +cylz@y,{g},25,0,5 25 {0.5 if h==0 else 5.8} 0 5 5 40",f"+box 1.5 48.5 1.5 23.5 1.5 10 ; +cylz@y,{g},25,0,5 25 {0.5 if h==0 else 5.8} 0 3.5 5 38.5")
# arm on an arm: plate, arm off it, arm on that, back to the plate's other side
L("arm-arm",1,"3,3,10","+box 0 60 0 40 0 10 ; +box 20 28 8 16 5 30 ; +box 20 28 8 50 24 30 ; +box 20 28 44 50 2 30 ; +box 20 28 36 50 2 8 ; +box 21 27 9 15 29 45","+box 1 59 1 39 1 10 ; +box 21 27 9 15 5 29 ; +box 21 27 9 49 25 29 ; +box 21 27 45 49 3 29 ; +box 21 27 36 49 3 7 ; +box 22 26 10 14 28 44")
# openings of both sides, several faces
L("two-sides",1.5,"47,3,10 30,3,0","+box 0 50 0 25 0 10 ; +box 20 30 -3 8 -20 30","+box 1.5 48.5 1.5 23.5 0 10 ; +box 21.5 28.5 -1.5 6.5 -18.5 28.5")
L("two-sides-hole",1.5,"47,3,10 47,3,0","+box 0 50 0 25 0 10 ; +box 20 30 -3 8 0 30 ; -box 31 36 4 9 -1 11 ; -cylz 17 5 0 2 -1 11 20","+box 1.5 48.5 1.5 23.5 0 10 ; +box 21.5 28.5 -1.5 6.5 0 28.5 ; -box 29.5 37.5 2.5 10.5 -1 11 ; -cylz 17 5 0 3.5 -1 11")
# pocket floor on a sphere, a cone's side
for t in (0.5,1): L(f"ball-floor-{t}",t,"0,0,-9.9","+box -20 20 -20 20 -20 0 ; -ball 0 0 0 10",f"+box {-20+t} {20-t} {-20+t} {20-t} {-20+t} {-t}")
# rounded segment with steps: opened round wall over 180 deg, a boss across its end, and holes
for t in (1,2):
  for c in (0,-8,-14):
    s=f"+cylz 0 0 0 20 0 30 30 ; -box -50 {c} -50 50 -1 31"; h=f"+cylz 0 0 0 20 {t} {30-t} ; -box -50 {c+t} -50 50 -1 31"
    p="20,0,28.7" if c>-19 else ""
    for n,a,b in (("",'',''),("-holes",f" ; -box -50 50 3 7 5 10 ; -box -50 50 -7 -3 18 23",f" ; -box -50 50 {3-t} {7+t} {5-t} {10+t} ; -box -50 50 {-7-t} {-3+t} {18-t} {23+t}"),
        ("-flange"," ; +cylz 0 0 0 26 -8 0.0 30 ; -box -50 %s -50 50 -9 1"%c,None),("-ring", " ; +cylz 0 0 0 26 20 30 30 ; -box -50 %s -50 50 19 31"%c, None)):
        if b is None:
            z=(-8,0) if n=="-flange" else (20,30)
            b=f" ; +cylz 0 0 0 {26-t} {z[0]+t} {z[1]-t if n=='-ring' else -t} ; -box -50 {c+t} -50 50 -60 61"
            hh=h.replace(f"20 {t} {30-t}",f"20 {-t if n=='-flange' else t} {30-t if n=='-flange' else 20+t}")
            L(f"seg{c}{n}-{t}",t,"20,0,10",s+a,hh+b); continue
        L(f"seg{c}{n}-{t}",t,"20,0,28.7",s+a,h+b)
print("\n".join(o))
