# STEP files of review_n4_probe under FreeCAD: DIR=... freecadcmd review/occ.py ; volume against the closed form
import os,glob,math,Part
d=os.environ["DIR"]; pi=math.pi
unit={"whole":4*pi/3,"wedge":4/3*2,"zone":pi*(.8-.8**3/3),"band":2/2*2*(.8-.8**3/3)/1,"pit":None}
unit["wedge"]=4*pi/3*4/(2*pi); unit["band"]=unit["zone"]*2/(2*pi)
res={}
for f in sorted(glob.glob(d+"/*.step")):
    n,p,i=os.path.basename(f)[:-5].split("-"); r=float(open(f[:-5]+".txt").readline().split()[1])
    s=Part.Shape(); s.read(f)
    V=(4*4*2*r-2*pi/3*r) if n=="pit" else unit[n]*r
    e=s.Volume/(V*1e9)-1
    res.setdefault((n,int(i),r),[]).append("%s%+.1e"%("" if s.isValid() else "INVALID",e))
for k,v in sorted(res.items()): print("%-6s %2d %-20r %s"%(*k,"  ".join(v)))
