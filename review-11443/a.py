from gen import *
d=math.radians
for a in (45,40,50,225):
    print(line(f"quad{a}","nos",.001,rod(.01,.03,4,d(a)),hole(.006)))
print(line("quad45-spin1","n",.001,rod(.01,.03,4,d(45)),hole(.006,2,1.0)))
print(line("tri","nos",.001,rod(.01,.03,3,d(43)),hole(.006)))
print(line("hex","n",.001,rod(.01,.03,6,d(43)),hole(.006)))
print(line("quadtee","nos",.0005,rod(.01,.03,4,math.asin(.595)),branch(.006,2,.3)))
