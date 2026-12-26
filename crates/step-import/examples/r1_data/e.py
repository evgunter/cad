for t in (1,1.5,2):
  for w in (0.3,0.8,1.4):
    for a in (90,180,250):
      import math
      h=math.radians(a/2)
      print(f"thin-band-{w}-{a} ; {t} ; {10*math.cos(h):.4f},{10+w/2},{-10*math.sin(h):.4f} ; +turn {a} 0,0 20,0 20,10 10,10 10,{10+w} 0,{10+w} =")
    print(f"thin-flat-{w} ; {t} ; {15+w/2},15,10 ; +box 0 {15+w} 0 15 0 20 ; +box 0 15 0 40 0 20 =")
  # the same narrow band as an arc of a round bar beside a rib
  for w in (0.03,0.06,0.1):
    print(f"rib-{w} ; {t} ; {-20*math.sin(0.5-w/2):.4f},{20*math.cos(0.5-w/2):.4f},10 ; +cylz 0 0 0 20 0 20 90 ; -box -50 {-20*math.sin(0.5):.4f} -50 50 -1 21 ; +box {-20*math.sin(0.5-w):.4f} 2 0 32 0 20 =")
