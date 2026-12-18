import sys
import os
R=os.environ.get('MUT_ROOT','/home/user/cad')+'/crates/'
LQ=R+'geom-brep/src/curve_face/line_quadric.rs'; PO=R+'geom-brep/src/curve_face/pose.rs'; SC=R+'topo/src/solid_contain.rs'
def sub(path,old,new,count=1):
    s=open(path).read(); assert s.count(old)>=1, (path,old); 
    if count: assert s.count(old)==count,(path,old,s.count(old))
    open(path,'w').write(s.replace(old,new))
m=sys.argv[1]
if m=='M1':   # the datum is the stated point
    sub(LQ,"    let shift = foot.chosen_point();\n    (shift, line.origin + line.dir.get() * shift)","    let shift = foot.chosen_point() * T::zero();\n    (shift, line.origin + line.dir.get() * shift)")
elif m=='M2': # roots read on the Zero arm (graze pose skipped)
    sub(PO,"        Ok(Sign::Positive) => LineQuadric::Two(centred.roots(disc)),","        Ok(Sign::Positive | Sign::Zero) => LineQuadric::Two(centred.roots(disc.max(T::zero()))),")
    sub(PO,"        Ok(Sign::Zero) => LineQuadric::Graze {\n            at,\n            value,\n            bend,\n            radius,\n        },\n        Err(diag) => LineQuadric::Undecided {","        Err(diag) => LineQuadric::Undecided {")
elif m=='M3': # the wall's foot unclamped
    sub(LQ,"    let (shift, p) = datum(line, free.max(lo).min(hi));\n    let w = wall.offset(p);","    let (shift, p) = datum(line, free + (lo - lo) + (hi - hi));\n    let w = wall.offset(p);")
elif m=='M4': # the clamp at the wrong end
    sub(LQ,"    let (shift, p) = datum(line, free.max(lo).min(hi));\n    let w = wall.offset(p);","    let (shift, p) = datum(line, free.min(lo).max(hi));\n    let w = wall.offset(p);")
elif m=='M5': # the plane's advance from a plain dot product
    sub(SC,"        let t = (T::zero() - geom::plane_offset(origin, normal, q)) / denom;","        let t = (origin - q).dot(normal) / denom;")
elif m=='M6': # b exactly zero on the sphere
    sub(LQ,"        coeffs: [a2, w.dot(d), w.norm_squared() - radius.powi(2)],\n        offset: w,\n    }\n}\n\n/// **A line × quadric quadratic read","        coeffs: [a2, T::zero(), w.norm_squared() - radius.powi(2)],\n        offset: w,\n    }\n}\n\n/// **A line × quadric quadratic read")
elif m=='M7': # roots read on the indefinite arm
    sub(PO,"        Err(diag) => LineQuadric::Undecided {\n            diag,\n            at,\n            value,\n            bend,\n            radius,\n        },\n    }\n}","        Err(_) => LineQuadric::Two(centred.roots(disc.max(T::zero()))),\n    }\n}")
elif m=='M8': # the cone's charge deleted
    sub(LQ,"        a.abs() * geom_core::rounding_charge(self.far * self.near)\n            + T::from_f64(2.0) * b.abs() * geom_core::rounding_charge(self.far * self.speed)","        (a.abs() * geom_core::rounding_charge(self.far * self.near)\n            + T::from_f64(2.0) * b.abs() * geom_core::rounding_charge(self.far * self.speed)) * T::zero()")
    sub(LQ,"        residual / (T::from_f64(2.0) * disc.sqrt())\n            + geom_core::rounding_charge(shift.abs() + s.abs())","        (residual / (T::from_f64(2.0) * disc.sqrt())\n            + geom_core::rounding_charge(shift.abs() + s.abs())) * T::zero()")
print('applied',m)
