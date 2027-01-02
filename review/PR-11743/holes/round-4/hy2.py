"""The second set of cones, hy2/: run in this folder, after `mkdir hyp hy2`; `python3 hypgen.py` makes the first.
a = the slope in degrees, s = how far the hyperbolas' parameter is drawn to one end,
z = the pocket's stretch of the height, lab/bare = the outer bound labelled or not. Each file's true volume is in hy2/vol.tsv.
Lost on the join at 1e-9 (every one `bare`): hyp/a3-con-bare-z3, and in hy2
a1.5-s40-z3  a2-s10-z0  a2-s40-z0  a2.5-s10-z1  a2.5-s40-z0  a2.5-s40-z1  a3-s10-z1  a3-s10-z2
a3-s40-z0  a3-s40-z1  a3-s40-z2  a4-s40-z0  a4-s40-z1  a4-s40-z2  a6-s40-z1  a6-s40-z2"""
import hypgen as h
with open('hy2/vol.tsv','w') as out:
    for al in (1,1.5,2,2.5,3,4,6):
        for sp in (1,10,40):
            for zi,z in enumerate(((.5,.8),(.3,.8),(.2,.9),(.6,.65))):
                for lab in (0,1):
                    p='hy2/a%s-s%d-z%d-%s.step'%(al,sp,zi,'lab' if lab else 'bare')
                    out.write('%s\t%.15e\n'%(p,h.make(p,al,1,lab,z=z,spd=float(sp))))
