import math
def L(n,t,pts,ops,hol): print(f"{n} ; {t} ; {pts} ; {' ; '.join(ops)} = {' ; '.join(hol)}")
for t in (1,2):
  P=f"+box {t} {60-t} {t} {40-t} {t} 10"
  # a tower beside a through hole: the hole's outline crosses the hollow's round it
  L("hole+tower",t,"3,3,10",["+box 0 60 0 40 0 10","+box 12 20 10 30 5 30","-box 20 40 10 30 -5 40"],[P,f"-box {20-t} {40+t} {10-t} {30+t} -5 40",f"+box {12+t} {20-t} {10+t} {30-t} {t} {30-t}"])
  L("hole+narrow-tower",t,"3,3,10",["+box 0 60 0 40 0 10","+box 10 20 14 26 5 30","-box 20 40 10 30 -5 40"],[P,f"-box {20-t} {40+t} {10-t} {30+t} -5 40",f"+box {10+t} {20-t} {14+t} {26-t} {t} {30-t}"])
  L("roundhole+tower",t,"3,3,10",["+box 0 60 0 40 0 10","+box 10 30 14 26 5 30","-cylz 34 20 0 10 -5 40 30"],[P,f"-cylz 34 20 0 {10+t} -5 40",f"+box {10+t} {30-t} {14+t} {26-t} {t} {30-t}",f"-cylz 34 20 0 {10+t} -5 40"])
  L("roundhole+rod",t,"3,3,10",["+box 0 60 0 40 0 10","+cylz 20 20 0 7 5 30 15","-cylz 34 20 0 10 -5 40 30"],[P,f"+cylz 20 20 0 {7-t} {t} {30-t}",f"-cylz 34 20 0 {10+t} -5 40"])
  L("2towers",t,"3,3,10",["+box 0 60 0 40 0 10","+box 12 20 14 26 5 30","+box 40 48 14 26 5 30","-box 20 40 10 30 -5 40"],[P,f"-box {20-t} {40+t} {10-t} {30+t} -5 40",f"+box {12+t} {20-t} {14+t} {26-t} {t} {30-t}",f"+box {40+t} {48-t} {14+t} {26-t} {t} {30-t}"])
  L("hole+tower+edgetower",t,"3,3,10",["+box 0 60 0 40 0 10","+box 10 20 14 26 5 30","-box 20 40 10 30 -5 40","+box 50 60 5 35 5 25"],[P,f"-box {20-t} {40+t} {10-t} {30+t} -5 40",f"+box {10+t} {20-t} {14+t} {26-t} {t} {30-t}",f"+box {50+t} {60-t} {5+t} {35-t} {t} {25-t}"])
  # voids: an L-shaped and a stepped one, with a hole
