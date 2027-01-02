#![allow(clippy::all, missing_docs)]
//! An oracle of contact records by points, that does not use `landings`.
use geom_core::{Point2, Point3, Tol};
use std::collections::{BTreeMap, BTreeSet};
use topo::{AtRestBody, Body, BooleanBody, BooleanOp, BooleanResult, Cell, EdgeKey, FaceKey, LoopKey, VertexKey, test_support as fx};
pub type B = AtRestBody<f64>;
pub type P3 = [f64; 3];
pub fn tol() -> Tol { Tol::witness() }
pub fn sub(a: P3, b: P3) -> P3 { [a[0]-b[0],a[1]-b[1],a[2]-b[2]] }
pub fn dot(a: P3, b: P3) -> f64 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: P3, b: P3) -> P3 { [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]] }
pub fn len(a: P3) -> f64 { dot(a,a).sqrt() }
pub fn arr(p: Point3<f64>) -> P3 { [p.x,p.y,p.z] }
pub struct R(pub u64);
impl R {
    pub fn n(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9); z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb); z ^ (z >> 31) }
    pub fn k(&mut self, n: usize) -> usize { (self.n() % n as u64) as usize }
    pub fn of<T: Copy>(&mut self, xs: &[T]) -> T { xs[self.k(xs.len())] }
}
#[derive(Clone)]
pub struct E { pub line: bool, pub pts: Vec<P3>, pub ends: [VertexKey; 2] }
pub struct F { pub n: Option<P3>, pub o: P3, pub u: P3, pub v: P3, pub loops: Vec<Vec<[f64;2]>>, pub edges: BTreeSet<EdgeKey>, pub verts: BTreeSet<VertexKey> }
pub struct Geo { pub v: BTreeMap<VertexKey, P3>, pub e: BTreeMap<EdgeKey, E>, pub f: BTreeMap<FaceKey, F> }
const N: usize = 256;
pub fn seg(p: P3, a: P3, b: P3) -> (f64, f64) { let d = sub(b,a); let l = dot(d,d); let t = if l == 0.0 {0.0} else {(dot(sub(p,a),d)/l).clamp(0.0,1.0)}; (len(sub(p,[a[0]+t*d[0],a[1]+t*d[1],a[2]+t*d[2]])), t) }
pub fn dist_poly(p: P3, e: &E) -> f64 { e.pts.windows(2).map(|w| seg(p,w[0],w[1]).0).fold(f64::MAX,f64::min) }
pub fn geo(b: &Body<f64>) -> Geo {
    let mut g = Geo { v: BTreeMap::new(), e: BTreeMap::new(), f: BTreeMap::new() };
    for (k, d) in b.vertices() { g.v.insert(k, arr(*b.get_point(d.point).unwrap())); }
    for (k, ed) in b.edges() {
        let e = b.edge(k).unwrap(); let c = e.certified().unwrap(); let (a, z) = c.params();
        let line = matches!(c.carrier(), geom::Curve3::Line(_));
        let n = if line { 1 } else { N };
        let pts: Vec<P3> = (0..=n).map(|i| arr(c.carrier().eval(a + (z-a)*i as f64/n as f64))).collect();
        let r = ed; let s = b.get_half_edge(r.he_plus).unwrap().start; let t = b.get_half_edge(r.he_minus).unwrap().start;
        g.e.insert(k, E { line, pts, ends: [s,t] });
    }
    for (k, d) in b.faces() {
        let plane = matches!(b.get_surface(d.surface), Ok(geom::Surface::Plane{..}));
        let mut loops3 = vec![]; let mut edges = BTreeSet::new(); let mut verts = BTreeSet::new();
        for l in core::iter::once(d.outer).chain(d.rings.iter().copied()) {
            let mut lp: Vec<P3> = vec![];
            let topo::LoopBoundary::Cycle { first } = b.get_loop(l).unwrap().boundary else { continue };
            for he in b.loop_cycle(first).unwrap() {
                let h = b.get_half_edge(he).unwrap(); edges.insert(h.edge); verts.insert(h.start);
                let e = &g.e[&h.edge]; let plus = b.get_edge(h.edge).unwrap().he_plus == he;
                let mut p = e.pts.clone(); if !plus { p.reverse(); } p.pop(); lp.extend(p);
            }
            loops3.push(lp);
        }
        // newell on outer
        let mut n = [0.0;3]; if let Some(lp) = loops3.first() { for i in 0..lp.len() { let c = cross(sub(lp[i],lp[0]), sub(lp[(i+1)%lp.len()],lp[0])); for j in 0..3 { n[j]+=c[j]; } } }
        let l = len(n);
        let ok = plane && l > 1e-9;
        let n = if ok {[n[0]/l,n[1]/l,n[2]/l]} else {[0.0,0.0,1.0]};
        let t = if n[0].abs()<0.7 {[1.0,0.0,0.0]} else {[0.0,1.0,0.0]}; let u = cross(n,t); let lu = len(u); let u=[u[0]/lu,u[1]/lu,u[2]/lu]; let v = cross(n,u);
        let o = loops3.first().and_then(|l| l.first().copied()).unwrap_or([0.0;3]);
        let loops = loops3.iter().map(|l| l.iter().map(|&p| { let q = sub(p,o); [dot(q,u),dot(q,v)] }).collect()).collect();
        g.f.insert(k, F { n: ok.then_some(n), o, u, v, loops, edges, verts });
    }
    g
}
impl F {
    /// Whether `p` is in the interior of the face, clear of its boundary by `m`.
    pub fn holds(&self, p: P3, m: f64) -> bool {
        let Some(n) = self.n else { return false };
        let q = sub(p,self.o); if dot(q,n).abs() > 1e-7 { return false; }
        let q = [dot(q,self.u),dot(q,self.v)]; let mut odd = false;
        for l in &self.loops { for i in 0..l.len() { let (a,b)=(l[i],l[(i+1)%l.len()]);
            if seg([q[0],q[1],0.0],[a[0],a[1],0.0],[b[0],b[1],0.0]).0 < m { return false; }
            if (a[1]>q[1]) != (b[1]>q[1]) && q[0] < a[0]+(q[1]-a[1])*(b[0]-a[0])/(b[1]-a[1]) { odd = !odd; } } }
        odd
    }
}
const M: f64 = 2e-5;
fn at(e: &E, t: f64) -> P3 { let n = e.pts.len()-1; let x = t*n as f64; let i = (x.floor() as usize).min(n-1); let f = x-i as f64; let (a,b)=(e.pts[i],e.pts[i+1]); [a[0]+f*(b[0]-a[0]),a[1]+f*(b[1]-a[1]),a[2]+f*(b[2]-a[2])] }
fn inside(e: &E, p: P3) -> bool { dist_poly(p,e) < 5e-6 && len(sub(p,e.pts[0]))>M && len(sub(p,*e.pts.last().unwrap()))>M }
fn ee(a: &E, b: &E) -> bool {
    let k = 160; let mut best = (f64::MAX,0.0);
    for i in 1..k { let t = (i as f64 + 0.137)/ (k as f64+0.3); let p = at(a,t); if inside(b,p) && len(sub(p,a.pts[0]))>M && len(sub(p,*a.pts.last().unwrap()))>M { return true; } let d = dist_poly(p,b); if d<best.0 {best=(d,t);} }
    let mut cand = vec![best.1]; for i in 1..k { let f=|i:usize| dist_poly(at(a,i as f64/k as f64),b); if f(i)<=f(i-1)&&f(i)<=f(i+1)&&f(i)<0.05 {cand.push(i as f64/k as f64);} }
    for c in cand { let (mut lo, mut hi)=((c-1.5/k as f64).max(0.0),(c+1.5/k as f64).min(1.0)); for _ in 0..70 { let (x,y)=(lo+(hi-lo)*0.382,lo+(hi-lo)*0.618); if dist_poly(at(a,x),b)<dist_poly(at(a,y),b){hi=y}else{lo=x} }
        let p = at(a,(lo+hi)/2.0); if inside(b,p)&&len(sub(p,a.pts[0]))>M&&len(sub(p,*a.pts.last().unwrap()))>M {return true;} }
    false
}
fn ef(e: &E, f: &F) -> bool { (1..200).any(|i| f.holds(at(e,(i as f64+0.137)/200.4),M)) }
pub fn ff(a: &F, b: &F) -> bool {
    let (Some(n),Some(m)) = (a.n,b.n) else {return false}; if len(cross(n,m))>1e-9||dot(sub(b.o,a.o),n).abs()>1e-7 {return false;}
    let l = &a.loops[0]; let (mut x0,mut x1,mut y0,mut y1)=(f64::MAX,f64::MIN,f64::MAX,f64::MIN); for p in l {x0=x0.min(p[0]);x1=x1.max(p[0]);y0=y0.min(p[1]);y1=y1.max(p[1]);}
    for i in 0..60 { for j in 0..60 { let (s,t)=(x0+(x1-x0)*(i as f64+0.417)/60.0,y0+(y1-y0)*(j as f64+0.391)/60.0); let p=[a.o[0]+s*a.u[0]+t*a.v[0],a.o[1]+s*a.u[1]+t*a.v[1],a.o[2]+s*a.u[2]+t*a.v[2]]; if a.holds(p,M)&&b.holds(p,M){return true;} } }
    false
}
pub fn meets(g: &Geo, a: Cell, b: Cell) -> Option<bool> {
    let (a,b) = if a<=b {(a,b)} else {(b,a)};
    let curved = |f: FaceKey| g.f[&f].n.is_none();
    Some(match (a,b) {
        (Cell::Vertex(x),Cell::Vertex(y)) => len(sub(g.v[&x],g.v[&y]))<1e-7,
        (Cell::Vertex(x),Cell::Edge(e)) | (Cell::Edge(e),Cell::Vertex(x)) => inside(&g.e[&e],g.v[&x]),
        (Cell::Vertex(x),Cell::Face(f)) | (Cell::Face(f),Cell::Vertex(x)) => { if curved(f){return None} g.f[&f].holds(g.v[&x],M) }
        (Cell::Edge(x),Cell::Edge(y)) => ee(&g.e[&x],&g.e[&y]),
        (Cell::Edge(e),Cell::Face(f)) | (Cell::Face(f),Cell::Edge(e)) => { if curved(f){return None} ef(&g.e[&e],&g.f[&f]) }
        (Cell::Face(x),Cell::Face(y)) => { if curved(x)||curved(y){return None} ff(&g.f[&x],&g.f[&y]) }
    })
}
fn r6(x: f64) -> i64 { (x*1e5).round() as i64 }
pub fn q(p: P3) -> String { format!("{},{},{}",r6(p[0]),r6(p[1]),r6(p[2])) }
/// A cell by its geometry alone.
pub fn said(g: &Geo, c: Cell) -> String {
    match c { Cell::Vertex(v) => format!("v({})",q(g.v[&v])),
        Cell::Edge(e) => { let e=&g.e[&e]; let mut s=[q(e.pts[0]),q(*e.pts.last().unwrap())]; s.sort(); format!("e({}~{}~{})",s[0],q(at(e,0.5)),s[1]) }
        Cell::Face(f) => { let f=&g.f[&f]; let mut s: Vec<String>=f.edges.iter().map(|&e| said(g,Cell::Edge(e))).collect(); s.sort(); format!("F{:?}[{}]",f.n.map(|n| n.map(r6)),s.join(" ")) } }
}
/// (records that do not hold, meetings with no record, duplicates, curved skipped)
pub fn audit(r: &BooleanBody<f64>) -> (Geo, Vec<String>, Vec<String>, usize) {
    let b: &Body<f64> = &r.body; let g = geo(b);
    let mut have = BTreeSet::new(); let mut bad = vec![]; let mut skip = 0;
    for row in r.contacts().rows() { let [a,c] = row.record.cells(); let k = if a<=c {(a,c)} else {(c,a)};
        if !have.insert(k) { bad.push(format!("DUP {} {}",said(&g,a),said(&g,c))); }
        match meets(&g,a,c) { None => skip+=1, Some(true)=>{}, Some(false)=> bad.push(format!("FALSE {} {}",said(&g,a),said(&g,c))) } }
    let mut lost = vec![];
    let mut cells: Vec<Cell> = g.v.keys().map(|&v| Cell::Vertex(v)).chain(g.e.keys().map(|&v| Cell::Edge(v))).chain(g.f.keys().map(|&v| Cell::Face(v))).collect(); cells.sort();
    for (i,&a) in cells.iter().enumerate() { for &c in &cells[i+1..] { let k = if a<=c {(a,c)} else {(c,a)}; if have.contains(&k) {continue;}
        let inc = match (a,c) { (Cell::Edge(e),Cell::Face(f))|(Cell::Face(f),Cell::Edge(e)) => g.f[&f].edges.contains(&e), (Cell::Vertex(v),Cell::Face(f))|(Cell::Face(f),Cell::Vertex(v)) => g.f[&f].verts.contains(&v), (Cell::Vertex(v),Cell::Edge(e))|(Cell::Edge(e),Cell::Vertex(v)) => g.e[&e].ends.contains(&v), _=>false };
        if inc {continue;}
        // Beside a record whose cells' closures hold the two: its ends say it.
        let clo = |x: Cell, of: Cell| x==of || match (x,of) { (Cell::Vertex(v),Cell::Edge(e)) => g.e[&e].ends.contains(&v), (Cell::Vertex(v),Cell::Face(f)) => g.f[&f].verts.contains(&v), (Cell::Edge(e),Cell::Face(f)) => g.f[&f].edges.contains(&e), _=>false };
        if have.iter().any(|&(p,q)| (clo(a,p)&&clo(c,q))||(clo(a,q)&&clo(c,p))) { continue; }
        if meets(&g,a,c)==Some(true) { lost.push(format!("LOST {} {}",said(&g,a),said(&g,c))); } } }
    bad.sort(); lost.sort(); (g,bad,lost,skip)
}
pub fn looped(b: &Body<f64>, l: LoopKey, g: &Geo) -> String {
    let topo::LoopBoundary::Cycle { first } = b.get_loop(l).unwrap().boundary else { return "pt".into() };
    let parts: Vec<String> = b.loop_cycle(first).unwrap().into_iter().map(|he| { let h=b.get_half_edge(he).unwrap(); format!("{}~{}",q(g.v[&h.start]),q(at(&g.e[&h.edge],0.5))) }).collect();
    (0..parts.len()).map(|k| [&parts[k..],&parts[..k]].concat().join(" ")).min().unwrap()
}
pub fn faced(b: &Body<f64>, f: FaceKey, g: &Geo) -> String { let d=b.get_face(f).unwrap(); let mut r: Vec<_>=d.rings.iter().map(|&l| looped(b,l,g)).collect(); r.sort(); format!("[{}|{}]",looped(b,d.outer,g),r.join("|")) }
/// Everything of a result by geometry: faces with what they hold, records.
pub fn whole(r: &BooleanBody<f64>, ops: [&B;2], g: &Geo) -> (Vec<String>, Vec<String>) {
    let b: &Body<f64>=&r.body; let og=[geo(ops[0]),geo(ops[1])];
    let mut f: Vec<String> = b.faces().map(|(k,_)| { let held = r.holdings.of(k).and_then(|h| h.faces()).map_or("?".to_owned(),|h| { let mut v: Vec<_>=h.iter().map(|m| format!("{}{}",m.0,faced(ops[m.0],m.1,&og[m.0]))).collect(); v.sort(); v.join("+") }); format!("{}<{held}>",faced(b,k,g)) }).collect(); f.sort();
    let mut c: Vec<String> = r.contacts().rows().iter().map(|x| { let [a,b]=x.record.cells(); let mut s=[said(g,a),said(g,b)]; s.sort(); s.join(" ") }).collect(); c.sort(); (f,c)
}
pub fn run(o: BooleanOp, a: &B, b: &B) -> Result<BooleanBody<f64>, String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::boolean_op_with(o,a,b,topo::SweepStrategy::Realized,tol()))) {
        Err(_) => Err("PANIC".into()), Ok(Ok(BooleanResult::Body(b)))=>Ok(b), Ok(Ok(_))=>Err("EMPTY".into()), Ok(Err(e))=>{ let s=format!("{e:?}"); let mut o=String::new(); let mut l=' '; for c in s.chars().take(900){let c=if c.is_ascii_digit(){'#'}else{c}; if !(c=='#'&&l=='#'){o.push(c)} l=c;} Err(o.chars().take(230).collect()) } }
}
pub fn turned(o: BooleanOp, a: &B, b: &B, n: usize, by: usize) -> Result<BooleanBody<f64>, String> { topo::join_segments_in_order(Some((0..n).map(|i|(i+by)%n).collect())); let r=run(o,a,b); topo::join_segments_in_order(None); r }
pub fn sites(o: BooleanOp, a: &B, b: &B) -> usize { std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fx::boolean_segment_sites(o,a,b,tol()).ok().flatten().map_or(0,|s|s.1.len()))).unwrap_or(0) }
pub fn fin(b: Body<f64>) -> Option<B> { topo::finish(topo::Built::of(b),tol()).ok() }
pub fn arcs(p: &[((f64,f64),f64)], z: (f64,f64)) -> Option<B> { let v=p.iter().map(|&((x,y),b)|(Point2::new(x,y),b)).collect(); std::panic::catch_unwind(||fin(sweep::test_support::prism_at(v,z.0,z.1-z.0,tol()))).ok().flatten() }
pub fn poly(p: &[(f64,f64)], z: (f64,f64)) -> Option<B> { arcs(&p.iter().map(|&p|(p,0.0)).collect::<Vec<_>>(),z) }
pub fn along_x(p: &[(f64,f64)], x: (f64,f64)) -> Option<B> { std::panic::catch_unwind(|| { let mut b=Body::<f64>::new(); fx::prism_ops(&mut b,p,x,|y,z,x|Point3::new(x,y,z),fx::FaceGeometry::Certified,tol()); fx::describe_as_intersections(&mut b,tol()); fin(b) }).ok().flatten() }
pub fn vol(b: &B) -> f64 { topo::mass_properties_structural(b,tol()).map(|m|m.volume).unwrap_or_else(|_| topo::mass_properties(b,tol(),fx::pinned_resolution(tol())).map_or(f64::NAN,|m|m.enclosure.volume)) }

/// Tier 3' on the body's own records: what it refuses.
pub fn census(r: &BooleanBody<f64>) -> String { match topo::validate_pseudomanifold(&r.body, r.contacts(), tol()) { Ok(_) => "3' ok".into(), Err(e) => { let mut k: Vec<String> = e.iter().map(|e| format!("{e:?}").chars().take(75).collect::<String>().chars().map(|c| if c.is_ascii_digit(){'#'}else{c}).collect()).collect(); k.sort(); k.dedup(); format!("3' REFUSES {k:?}") } } }

// ---- 11920
use geom_core::{Affine3, Vec3};
pub type P2 = (f64, f64);
/// Rings of plane faces that lie on the wrong piece, by sampled even-odd tests alone.
pub fn homes(r: &BooleanBody<f64>) -> Vec<String> {
    let g = geo(&r.body); let mut out = vec![];
    let ins = |l: &Vec<[f64;2]>, q: [f64;2]| { let mut odd=false; for i in 0..l.len(){let(a,b)=(l[i],l[(i+1)%l.len()]); if (a[1]>q[1])!=(b[1]>q[1])&&q[0]<a[0]+(q[1]-a[1])*(b[0]-a[0])/(b[1]-a[1]){odd=!odd;}} odd };
    let near = |l: &Vec<[f64;2]>, q: [f64;2]| (0..l.len()).map(|i|{let(a,b)=(l[i],l[(i+1)%l.len()]); seg([q[0],q[1],0.0],[a[0],a[1],0.0],[b[0],b[1],0.0]).0}).fold(f64::MAX,f64::min);
    for (k,f) in &g.f { if f.n.is_none(){continue;}
        for (i,l) in f.loops.iter().enumerate().skip(1) { for j in 0..l.len() { let (a,b)=(l[j],l[(j+1)%l.len()]); let q=[a[0]+0.371*(b[0]-a[0]),a[1]+0.371*(b[1]-a[1])];
            if near(&f.loops[0],q)>1e-4 && !ins(&f.loops[0],q) { out.push(format!("RING {i} of {k:?} OUTSIDE its outline")); break; }
            if let Some(m)=(1..f.loops.len()).find(|&m| m!=i && near(&f.loops[m],q)>1e-4 && ins(&f.loops[m],q)) { out.push(format!("RING {i} of {k:?} INSIDE ring {m}")); break; } } } }
    let fs: Vec<_> = g.f.iter().collect();
    for i in 0..fs.len() { for j in i+1..fs.len() { if let (Some(n),Some(m))=(fs[i].1.n,fs[j].1.n) { if dot(n,m)>0.5 && ff(fs[i].1,fs[j].1) { out.push(format!("FACES {:?} {:?} OVERLAP",fs[i].0,fs[j].0)); } } } }
    out
}
pub fn both(a:&B,b:&B)->Option<B>{ let mut m=(**a).clone(); topo::graft_disjoint_all_keyed(&mut m,&**b).ok()?; Some(topo::finish_assembled(topo::Assembled::of_solids(m),tol()).ok()?.body) }
pub fn moved(b:&B,axis:Vec3<f64>,a:f64,by:Vec3<f64>)->Option<B>{ let m=geom_core::test_support::rigid(&Affine3::rotation_about_axis(Point3::new(0.0,0.0,0.0),axis,a),tol()); let t=if a==0.0{b.clone()}else{fin(topo::transform_rigid(b,&m).ok()?.into())?}; let t=topo::transform_rigid(&t,&geom_core::RigidMotion::translation(by).ok()?).ok()?; fin(t.into()) }
/// A full turn about y of (radius, height) corners with bulges.
pub fn turned_y(p:&[(P2,f64)])->Option<B>{ let v:Vec<_>=p.iter().map(|&((x,y),b)|(Point2::new(x,y),b)).collect(); fin(std::panic::catch_unwind(||sweep::test_support::revolved_about_y(v,sweep::Revolution::Full,tol())).ok()?) }
/// The same about z through `c`, seam turned by `s`.
pub fn turned_z(p:&[P2],c:P2,s:f64)->Option<B>{ let b=turned_y(&p.iter().map(|&p|(p,0.0)).collect::<Vec<_>>())?; let b=moved(&b,Vec3::new(0.0,1.0,0.0),s,Vec3::new(0.0,0.0,0.0))?; moved(&b,Vec3::new(1.0,0.0,0.0),core::f64::consts::FRAC_PI_2,Vec3::new(c.0,c.1,0.0)) }
/// A V-groove from below whose tip runs from `p` to `q` at height `h`.
pub fn groove(p:P2,q:P2,w:f64,h:f64)->Option<B>{ let l=((q.0-p.0).powi(2)+(q.1-p.1).powi(2)).sqrt(); let b=along_x(&[(0.0,h),(-w,h-1.5),(w,h-1.5)],(0.0,l))?; moved(&b,Vec3::new(0.0,0.0,1.0),(q.1-p.1).atan2(q.0-p.0),Vec3::new(p.0,p.1,0.0)) }
pub fn vring(c:P2,r:f64,s:f64)->Option<B>{ turned_z(&[(r,1.0),(r-0.15,-0.5),(r+0.15,-0.5)],c,s) }
pub fn round(c:P2,r:f64,z:P2)->Option<B>{ arcs(&[((c.0+r,c.1),1.0),((c.0-r,c.1),1.0)],z) }
pub fn state(r:&BooleanBody<f64>)->String{ let g3=match topo::validate_geometric(&r.body,tol()){Ok(_)=>"g ok".into(),Err(e)=>format!("g REFUSES {:?}",e.iter().map(|e|format!("{e:?}").chars().take(50).collect::<String>()).collect::<Vec<_>>())}; let c=census(r); let h=homes(r);
    format!("BODY s{} f{} e{} r{} c{} V{:.6} {g3} {} {}",r.body.solids().count(),r.body.faces().count(),r.body.edges().count(),r.body.faces().map(|f|f.1.rings.len()).sum::<usize>(),r.contacts().len(),vol(&r.body),if c.contains("Unrecorded"){"3' UNRECORDED"}else if c.contains("ok"){"3' ok"}else{"3' other"},if h.is_empty(){"homes ok".into()}else{format!("HOMES {h:?}")}) }
/// Every turn's answer of one operation, one line each.
pub fn turns(tag:&str,o:BooleanOp,a:&B,b:&B,max:usize,want:Option<usize>,out:&mut String)->Option<B>{
    use std::fmt::Write as _;
    let mut seen=BTreeMap::<String,String>::new(); let n=sites(o,a,b); let step=(n/max.max(1)).max(1); let mut first=None; let mut by=0; let va=vol(a); let other=match o{BooleanOp::Subtract=>run(BooleanOp::Intersect,a,b),BooleanOp::Intersect=>run(BooleanOp::Subtract,a,b),_=>Err("U".into())}; let vo=match other{Ok(x)=>Some(vol(&x.body)),Err(e) if e=="EMPTY"=>Some(0.0),_=>None};
    loop { let r=if by==0{run(o,a,b)}else{turned(o,a,b,n,by)}; let line=match &r{Ok(x)=>{let sig=format!("s{} f{} e{} r{} c{}",x.body.solids().count(),x.body.faces().count(),x.body.edges().count(),x.body.faces().map(|f|f.1.rings.len()).sum::<usize>(),x.contacts().len()); let mut s=match seen.get(&sig){Some(s)=>s.clone(),None=>{let t=state(x);seen.insert(sig,t.clone());t}}; let h=homes(x); if !h.is_empty()&&!s.contains("HOMES"){s+=&format!(" HOMES {h:?}");} if let Some(w)=want{ if x.body.solids().count()!=w{s+=&format!(" WRONGCOUNT want {w}");}} if let Some(vo)=vo{let v:f64=s.split(" V").nth(1).and_then(|t|t.split(' ').next()).and_then(|t|t.parse().ok()).unwrap_or(f64::NAN); if (v+vo-va).abs()>1e-6{s+=" VOLBAD";}} s},Err(e)=>format!("ERR {}",e.chars().take(170).collect::<String>())};
        writeln!(out,"{tag}@{by} n{n} {line}").unwrap(); if by==0{first=r.ok().map(|x|x.body);} by+=step; if by>=n{break;} }
    first }

// ---- 11874's delta
use topo::{Backing, Operand, RowCell};
fn sampled(g: &Geo, c: Cell) -> Vec<P3> { match c { Cell::Vertex(v)=>vec![g.v[&v]], Cell::Edge(e)=>{let e=&g.e[&e];(0..=40).map(|i|at(e,i as f64/40.0)).collect()}, Cell::Face(_)=>vec![] } }
/// Whether `p` is in the closure of `c`; a curved face says yes.
fn closes(g: &Geo, c: Cell, p: P3) -> bool { match c { Cell::Vertex(v)=>len(sub(g.v[&v],p))<1e-6, Cell::Edge(e)=>dist_poly(p,&g.e[&e])<1e-5, Cell::Face(f)=>{let f=&g.f[&f]; f.n.is_none()||f.holds(p,0.0)||f.edges.iter().any(|e|dist_poly(p,&g.e[e])<1e-5)} } }
/// Each edge-edge record by place with what it cites, and what is wrong with the cites.
pub fn cited(r: &BooleanBody<f64>, ops: [&BooleanBodyOr;2]) -> (Vec<String>, Vec<String>) {
    let g=geo(&r.body); let og=[geo(ops[0].body()),geo(ops[1].body())]; let mut out=vec![]; let mut bad=vec![];
    for row in r.contacts().rows() { let [a,b]=row.record.cells(); let (Cell::Edge(ea),Cell::Edge(_))=(a,b) else {continue}; let e=&g.e[&ea]; let ends=[e.pts[0],*e.pts.last().unwrap()]; let mut cover=[false;2]; let mut said_=vec![];
        for c in row.cites.iter() { let cells: Vec<Option<(usize,Cell)>> = match c { Backing::Decided(i)=>{ let k=&r.coincidences[i as usize]; let mut v: Vec<_>=k.cells.iter().map(|c|match c{RowCell::Input{input,cell}=>Some((if *input==Operand::A{0}else{1},*cell)),_=>None}).collect(); said_.push(format!("D {:?} {}",k.site,v.iter().map(|c|c.map_or("tool".into(),|(i,c)|format!("{i}:{}",said(&og[i],c)))).collect::<Vec<_>>().join("&"))); v.retain(|c|c.is_some()); v }, Backing::Carried{input,record}=>{ let i=input as usize; let cs=ops[i].contacts().and_then(|c|c.rows().get(record as usize).map(|r|r.record.cells())); said_.push(format!("C{i} {}",cs.map_or("?".into(),|c|format!("{}|{}",said(&og[i],c[0]),said(&og[i],c[1]))))); cs.map_or(vec![],|c|c.map(|c|Some((i,c))).to_vec()) } };
            let touch: Vec<bool>=ends.iter().map(|&p|!cells.is_empty()&&cells.iter().flatten().all(|&(i,c)|closes(&og[i],c,p))).collect(); if !touch[0]&&!touch[1]&&!cells.is_empty(){ bad.push(format!("IRRELEVANT cite of {}: {}",said(&g,a),said_.last().unwrap().chars().take(200).collect::<String>())); } for k in 0..2{cover[k]|=touch[k];} }
        if cover!=[true,true] { bad.push(format!("END UNCOVERED {} {cover:?} by {}",said(&g,a),said_.len())); }
        said_.sort(); out.push(format!("{} <- {}",said(&g,a),said_.join(" ; "))); }
    let _=sampled; out.sort(); bad.sort(); (out,bad)
}
/// An operand with the records it holds.
pub struct BooleanBodyOr<'a>(pub &'a B);
impl BooleanBodyOr<'_> { pub fn body(&self)->&Body<f64>{ self.0 } pub fn contacts(&self)->Option<&topo::ContactRecords>{ Some(self.0.records()) } }
