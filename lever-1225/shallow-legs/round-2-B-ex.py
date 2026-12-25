from fractions import Fraction as Q
import re
for b in open('trace.txt').read().split('PROBE ')[1:]:
    m=re.search(r'pen=Point2 \{ x: (\S+), y: (\S+) \} heading=UnitVec2\(Vec2 \{ x: (\S+), y: (\S+) \}\) map=RigidMotion \{ origin: Point3 \{ x: (\S+), y: (\S+), z',b)
    al=re.search(r'along=(\S+) point=Point3 \{ x: (\S+), y: (\S+),',b)
    px,py,hx,hy,ox,oy=[Q(float(v.rstrip(',}'))) for v in m.groups()]
    e=Q(6.123233995736766e-17)
    # stored map: y_b = oy + e*px + py ; dir_y = e*hx + hy ; x_b= ox+px - e*py
    if 'origin: Point3 { x: 0.0, y: 600.0, z' not in b.split('surface=')[1]: continue
    gap=600-(oy+e*px+py); s=gap/(e*hx+hy); a=Q(float(al.group(1)))
    writ=(600-py)/hy
    print("y0",float(py),"built-exact(stored)",float((a-s))/1e-9,"eps; exact(stored)-exact(written)",float(s-writ)/1e-9,"eps")
