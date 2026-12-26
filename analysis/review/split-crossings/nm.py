from rods import *
# is it the placement? the same two rods, drawn on their own planes or as blocks' bores; then the first rod turned whole
d=Doc()
def tryit(nm,f):
    d=Doc(); n=f(d); ev=evaluate(d)
    if ev.succeeded(n): print(nm,'ok')
    else:
        try: ev.value(n)
        except Exception as e: print(nm,re.sub(r'\s+',' ',str(e))[-210:-60])
Z=lambda d:cyl(d,.6,4,slid(0,0,-1)); Y=lambda d,z=1.,x=0.:cyl(d,.4,6,axes_at((x,-3,z),(0,0,1),(1,0,0)))
tryit('second rod along x',lambda d:U(d,Z(d),cyl(d,.4,6,axes_at((-3,0,1),(0,1,0),(0,0,1)))))
tryit('second rod along x, seam up',lambda d:U(d,Z(d),cyl(d,.4,6,axes_at((-3,0,1),(0,0,-1),(0,1,0)))))
tryit('all moved by (.3,.2,.1)',lambda d:U(d,cyl(d,.6,4,slid(.3,.2,-.9)),cyl(d,.4,6,axes_at((.3,-2.8,1.1),(0,0,1),(1,0,0)))))
tryit('revolved rods',lambda d:U(d,rev(d,[(0,0),(.6,0),(.6,4),(0,4)],axes_at((0,0,-1),(1,0,0),(0,0,1))),rev(d,[(0,0),(.4,0),(.4,6),(0,6)],axes_at((0,-3,1),(0,0,1),(0,1,0)))))
tryit('with a far block in the list',lambda d:U(d,Z(d),Y(d),box(d,(9,10),(9,10),(0,1))))
tryit('a plain block with a rod bored, then the other',lambda d:S(d,box(d,(-2,2),(-2,2),(0,2)),Z(d),Y(d)))
