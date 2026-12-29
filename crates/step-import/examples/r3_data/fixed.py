# single cases worth asking by hand
o=[]
def L(n,t,pts,ops,hol=''): o.append(f"{n} ; {t} ; {pts} ; {ops} = {hol}")
E="+box 0 40 0 15 0 20 ; +box 0 15 0 40 0 20"
# a step lower than, as high as, and little higher than the wall
for h in (0.5,1.9,2,2.1,3.9,4,4.1,6): L(f"lowstep-{h}",2,"30,15,10",f"+box 0 40 0 15 0 20 ; +box 0 15 0 {15+h} 0 20", f"+box 2 38 2 15 2 18 ; +box 2 13 2 {13+h} 2 18")
# risers: a rib thinner than two walls, exactly two walls
for w in (1,3.9,4,4.1): L(f"rib-{w}",2,"5,15,10",f"+box 0 40 0 15 0 20 ; +box 20 {20+w} 0 30 0 20", f"+box 2 20 2 15 2 18 ; +box 20 38 2 13 2 18 ; +box 22 {18+w} 2 28 2 18")
# two openings that share a rising wall's two sides (T), both
L("tee-both",2,"5,15,10 35,15,10","+box 0 40 0 15 0 20 ; +box 15 25 0 40 0 20","+box 2 38 2 15 2 18 ; +box 17 23 2 38 2 18")
L("tee-one",2,"5,15,10","+box 0 40 0 15 0 20 ; +box 15 25 0 40 0 20","+box 2 17 2 15 2 18 ; +box 2 38 2 13 2 18 ; +box 17 23 2 38 2 18")
# stair, both treads and one
st="+box 0 45 0 10 0 20 ; +box 0 30 0 20 0 20 ; +box 0 15 0 30 0 20"
L("stair-low",2,"40,10,10",st,"+box 2 43 2 10 2 18 ; +box 2 28 2 18 2 18 ; +box 2 13 2 28 2 18")
L("stair-two",2,"40,10,10 20,20,10",st,"+box 2 43 2 10 2 18 ; +box 2 28 2 20 2 18 ; +box 2 13 2 28 2 18")
L("stair-low-shallow",2,"40,10,10","+box 0 45 0 10 0 20 ; +box 0 30 0 11.5 0 20 ; +box 0 15 0 30 0 20","+box 2 43 2 10 2 18 ; +box 2 13 2 28 2 18")
# pocket floor and the block's under side; the pocket near the block's side
for d in (1,3,3.9,4,4.1): L(f"pocket-near-side-{d}",2,"20,20,10",f"+box 0 40 0 40 0 30 ; -box {d} 35 5 35 10 40",f"+box 2 38 2 38 2 28 ; -box {d-2} 37 3 37 10 40")
L("pocket-two-floors",2,"10,20,10 30,20,18","+box 0 60 0 40 0 30 ; -box 5 20 5 35 10 40 ; -box 20 50 5 35 18 40","+box 2 58 2 38 2 28 ; -box 3 22 3 37 10 40 ; -box 18 52 3 37 18 40")
# holes tangent-ish to walls: through-hole at t from the outer edge etc
for d in (1,1.99,2,2.01,3.9,4,4.1): L(f"hole-near-edge-{d}",2,"30,15,38",f"+box 0 60 0 15 0 40 ; +box 0 15 0 40 0 40 ; -box 40 50 -1 16 {d} 12",f"+box 2 58 2 15 2 38 ; +box 2 13 2 38 2 38 ; -box 38 52 -1 15 {d-2} 14")
# a hole that cuts the opened face's own edge (a notch), beside the riser
L("notch",2,"30,15,30","+box 0 60 0 15 0 40 ; +box 0 15 0 40 0 40 ; -box 18 24 -1 16 -1 12","+box 2 58 2 15 2 38 ; +box 2 13 2 38 2 38 ; -box 16 26 -1 15 -1 14")
# the void
V="+box -20 60 -20 60 -20 40 ; -box 0 40 0 15 0 20 ; -box 0 15 0 40 0 20"
L("void-ell",2,"30,15,10",V,"+box -18 58 -18 58 -18 38 ; -box -2 42 -2 15 -2 22 ; -box -2 17 -2 42 -2 22")
L("void-post",2,"30,15,10",V+" ; +box 17 22 -5 20 5 12","")
L("void-post-far",2,"30,15,10",V+" ; +box 25 32 -5 20 5 12","")
# full turn: step, both steps, cones, a hole
for a in (180,360):
  for n,p in (("step","0,0 20,0 20,10 10,10 10,40 0,40"),("spool","0,0 20,0 20,10 10,10 10,40 20,40 20,50 0,50"),("cone-spool","0,0 20,0 20,10 10,10 7,40 20,40 20,50 0,50"),("plain","0,0 10,0 10,40 0,40"),("tube","4,0 20,0 20,10 10,10 10,40 4,40")):
    L(f"{n}-{a}",1,"0,30,-9.5",f"+turn {a} {p}")
    L(f"{n}-{a}-hole",1,"-7,30,-7",f"+turn {a} {p} ; -box@y,60,0,0,0 6 30 20 24 -2 2")
    L(f"{n}-{a}-two",1,"-7,30,-7",f"+turn {a} {p} ; -box@y,60,0,0,0 6 30 20 24 -2 2 ; -box@y,95,0,0,0 6 30 28 33 -2 2")
    L(f"{n}-{a}-near",1,"-7,30,-7",f"+turn {a} {p} ; -box@y,60,0,0,0 6 30 10.5 14 -2 2")
# boss on a round wall, alone and arm; near the end
for y in (20,5.4,1): L(f"cyl-boss-{y}",1,"0,30,-9.5",f"+turn 180 0,0 10,0 10,40 0,40 ; +box@y,90,0,0,0 0 25 {y} {y+6} -3 3")
L("ball-pocket",1,"0,0,-9.9","+box -20 20 -20 20 -20 0 ; -ball 0 0 0 10")
L("ball-dome-boss",1,"0,-6,7","+ball 0 0 0 10 ; -box -20 20 -20 20 -20 0 ; +box -2 2 -2 2 0 20")
# tilted risers
for g in (10,30,-10,-30): L(f"tilt-{g}",1.5,"35,10,10",f"+box 0 50 0 25 0 10 ; +box@y,{g},15,0,10 0 15 0 25 0 40")
for g in (10,30,45): L(f"turned-tower-{g}",1.5,"45,3,10",f"+box 0 50 0 40 0 10 ; +box@z,{g},25,20,0 18 32 -30 27 0 40")
print("\n".join(o))
