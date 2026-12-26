from gen import *
d=math.radians
print(line("tri-hole30","ns",.001,rod(.01,.03,3,0),hole(.0045,2,.2,turn=d(30))))
print(line("tri-hole32","n",.001,rod(.01,.03,3,0),hole(.0045,2,.2,turn=d(32))))
print(line("quad-2branch","ns",.001,rod(.01,.03,4,0),branch(.0055,2,.2,d(-32),(0,0,-.013)),branch(.0055,2,.9,d(122),(0,0,.013))))
print(line("hex-tee","n",.001,rod(.01,.03,6,d(30)),branch(.0053,2,.2)))
