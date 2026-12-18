import sys
which=sys.argv[1]
T='/home/user/cad/crates/topo/src/spline_trim.rs'
G='/home/user/cad/crates/geom-brep/src/pcurve_cache/spline_incidence.rs'
def sub(p,a,b):
    s=open(p).read(); assert s.count(a)==1,(which,s.count(a)); open(p,'w').write(s.replace(a,b))
if which=='weighted-first':
    sub(T,".map(|(c, &w)| [(c.x - ou) * w, (c.y - ov) * w, w])",".map(|(c, &w)| [c.x * w - ou * w, c.y * w - ov * w, w])")
elif which=='absolute':
    sub(T,".map(|(c, &w)| [(c.x - ou) * w, (c.y - ov) * w, w])",".map(|(c, &w)| { let _ = (ou, ov); [c.x * w, c.y * w, w] })")
    sub(T,"        let origin = origin.map(S::value_channel);","        let origin = origin.map(|_| 0.0);")
elif which=='patch-floor':
    sub(T,"        if !self.net.iter().all(|h| h[3].structure_positive()) {\n            return poison;\n        }\n","")
elif which=='bezier-cells':
    sub(T,"    if !columns.iter().flatten().all(|h| h[3].structure_positive()) {\n        return None;\n    }\n","")
elif which=='net-floor':
    sub(G,"        if !cell.net.iter().all(|h| h[3].structure_positive()) {\n            return T::from_f64(f64::NAN);\n        }\n","")
elif which=='piece-bbox':
    sub(T,"            if !w.structure_positive() {\n                return None;\n            }\n","")
