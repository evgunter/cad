from gen import *
# A run of three arcs (rulings at 0, 120, 240 deg). Branch A leaves at 144.8 deg, B at 264.8: each borders a face of a ruling
# whose back (180, 300) its wall leaves as it insets. No ruling of the cavity changes what it really meets.
d=math.radians
def two(n,*a): return line(n,"ns",.001,rod(.01,.035,3,0),*[branch(.006,2,.3+.4*i,d(x),(0,0,-.017+.034*i)) for i,x in enumerate(a)])
print(two("back1",144.8)); print(two("back2",144.8,264.8)); print(two("ctl",150,270))
print(two("mir2",215.2,335.2)); print(two("mixA",144.8,335.2)); print(two("mixB",215.2,264.8)); print(two("all3",144.8,264.8,24.8)); print(two("mir3",215.2,335.2,95.2))
