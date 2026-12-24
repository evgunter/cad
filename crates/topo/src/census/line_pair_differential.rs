//! Throwaway: pass 5's chain against `meet`'s LineLine arm.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, warnings)]
use super::*;
use super::segment_fuzz::{big, big_cross, big_dot, ratio};
use geom_brep::curve_pair::{SpanEnd, Span as CSpan};
use geom_core::Interval;
use std::collections::BTreeMap;
use test_utils::fuzz::Rng;
type V = [f64; 3];
fn cross(a: V, b: V) -> V { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
fn dot(a: V, b: V) -> f64 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
fn norm(a: V) -> f64 { dot(a,a).sqrt() }
fn add(a: V, b: V, s: f64) -> V { [a[0]+b[0]*s, a[1]+b[1]*s, a[2]+b[2]*s] }
fn unit(r: &mut Rng) -> V { loop { let v=[r.range(-1.0,1.0),r.range(-1.0,1.0),r.range(-1.0,1.0)]; let n=norm(v); if n>0.1&&n<1.0 {return v.map(|x|x/n);} } }

pub(super) fn old<T: Decide>(ea: &EdgeGeo<T>, eb: &EdgeGeo<T>, band: Band) -> String {
    let mut e = Vec::new();
    match ee_meeting(ea, eb, band, &mut e) {
        Some(Some(Meeting::Cross(_))) => "cross".into(),
        Some(Some(Meeting::Overlap(..))) => "overlap".into(),
        Some(None) => "none".into(),
        None => match &e[0] { ValidationError::CensusEscalated{cause} => format!("esc:{}", cause.predicate.unwrap_or("?")), o => format!("{o:?}") },
    }
}
pub(super) fn new<T: Decide + geom::StoresFoot>(ea: &EdgeGeo<T>, eb: &EdgeGeo<T>, shared: &[(usize, usize)], band: Band) -> String {
    let (ca, cb) = (ea.carrier(), eb.carrier());
    let (mut a, mut b) = (CSpan::new(&ca, (T::zero(), ea.len)), CSpan::new(&cb, (T::zero(), eb.len)));
    let w = [SpanEnd::Start, SpanEnd::Stop];
    for &(i, j) in shared {
        let p = if i == 0 { ea.p0 } else { ea.p1 };
        a = a.joined(w[i], p, band); b = b.joined(w[j], p, band);
    }
    let on = |ps: &[geom_brep::curve_pair::Meeting<T>]| ps.iter().any(|m| matches!((m.on_a, m.on_b), (Hit::On{..}, Hit::On{..})));
    let word = |s: bool| if s { "overlap".to_string() } else { "cross".to_string() };
    match curved::meet_unlogged(&a, &b, band) {
        Ok(m) if on(&m.points) => word(m.shared.is_some()),
        Ok(m) => "none".into(),
        Err(r) if on(&r.found) => format!("{}+ref", word(r.shared.is_some())),
        Err(r) => match r.fault { MeetFault::Escalated(c) | MeetFault::Touch(c) => format!("esc:{}", c.predicate.unwrap_or("?")), o => format!("{o:?}") },
    }
}
/// Zero (`z`) or in-band (`b`) vertex events of the pair, as passes 1 and 2 read them.
fn events(ea: &EdgeGeo<f64>, eb: &EdgeGeo<f64>, band: Band) -> &'static str {
    let (mut z, mut b) = (false, false);
    for p in [ea.p0, ea.p1] { for q in [eb.p0, eb.p1] {
        match gap_zero_reading(CensusRead::VertexVertex, Margin::norm3(p - q), band, &mut Vec::new()) { Some(Some(_)) => z = true, None => b = true, _ => {} } } }
    for (q, e) in [(ea.p0, eb), (ea.p1, eb), (eb.p0, ea), (eb.p1, ea)] {
        match on_edge_interior_reading(q, e, band, &mut Vec::new()) { Some(Some(_)) => z = true, None => b = true, _ => {} } }
    if z { "event" } else if b { "ev-in-band" } else { "NO-event" }
}
/// The length of `a` within `w` of segment `b`, over eps (the distance is convex along `a`).
fn run_len(a: (V,V), b: (V,V), w: f64) -> f64 {
    let sub = |p: V, q: V| [p[0]-q[0],p[1]-q[1],p[2]-q[2]];
    let d=sub(a.1,a.0); let f=|t:f64| { let p=add(a.0,d,t); let e=sub(b.1,b.0); let s=(dot(sub(p,b.0),e)/dot(e,e)).clamp(0.0,1.0); norm(sub(p,add(b.0,e,s))) };
    let (mut lo,mut hi)=(0.0,1.0); for _ in 0..200 { let (m,n)=(lo+(hi-lo)/3.0,hi-(hi-lo)/3.0); if f(m)<f(n) {hi=n} else {lo=m} }
    let t=(lo+hi)/2.0; if f(t)>w {return 0.0}
    let bis=|mut i:f64,mut o:f64| { if f(o)<=w {return o} for _ in 0..80 { let m=(i+o)/2.0; if f(m)<=w {i=m} else {o=m} } i };
    (bis(t,1.0)-bis(t,0.0))*norm(d)
}
fn kind(s: &str) -> String { s.split(':').next().unwrap().split('(').next().unwrap().to_string() }

fn lift<T: Decide>(v: V) -> Point3<T> { Point3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2])) }

/// Real distance between the segments (closed), least, by dense closed form in f64 about local coords.
fn seg_dist(a: (V,V), b: (V,V)) -> f64 {
    let sub = |p: V, q: V| [p[0]-q[0],p[1]-q[1],p[2]-q[2]];
    let pd = |p: V, (s,e): (V,V)| { let d=sub(e,s); let t=(dot(sub(p,s),d)/dot(d,d)).clamp(0.0,1.0); norm(sub(p,add(s,d,t))) };
    let mut m = pd(a.0,b).min(pd(a.1,b)).min(pd(b.0,a)).min(pd(b.1,a));
    let (u,v,w)=(sub(a.1,a.0),sub(b.1,b.0),sub(b.0,a.0));
    let n=cross(u,v); let nn=dot(n,n);
    // The crossing inside both, in exact arithmetic: an f64 cross product loses it far out.
    if nn>0.0 { let e=super::segment_fuzz::Exact::of(a,b);
        if e.fractions().iter().flatten().all(|f| *f >= 0.0) { m=m.min(e.gap()); } }
    m
}

fn run(label: &str, n: usize, mut draw: impl FnMut(&mut Rng, f64) -> (V,V,V,V, Vec<(usize,usize)>, String)) {
    let mut r = Rng::from_seed(0x5eed_1234);
    let mut cells: BTreeMap<String, (usize, Vec<String>, f64, f64)> = BTreeMap::new();
    let mut runs: BTreeMap<String,(f64,f64)> = BTreeMap::new();
    for eps in [1e-6, 1e-9] {
        let band = Band::new(eps, 10.0*eps).unwrap();
        for _ in 0..n {
            let (a0,a1,b0,b1,sh,what) = draw(&mut r, eps);
            let d = seg_dist((a0,a1),(b0,b1))/eps;
            fn both<T: Decide + geom::StoresFoot>(a0:V,a1:V,b0:V,b1:V,sh:&[(usize,usize)],band:Band)->(String,String,String){ 
                let mut keys = slotmap::SlotMap::<PointKey, ()>::with_key();
                let (mut ea, mut eb) = (segment::<T>((lift(a0),lift(a1))), segment::<T>((lift(b0),lift(b1))));
                ea.points=[Some(keys.insert(())),Some(keys.insert(()))];
                eb.points=[Some(keys.insert(())),Some(keys.insert(()))];
                for &(i,j) in sh { eb.points[j]=ea.points[i]; }
                let flip: Vec<_> = sh.iter().map(|&(i,j)|(j,i)).collect();
                (old(&ea,&eb,band), new(&ea,&eb,sh,band), new(&eb,&ea,&flip,band))
            }
            let (of,nf,nfr)=both::<f64>(a0,a1,b0,b1,&sh,band);
            let (oi,ni,_)=both::<Interval>(a0,a1,b0,b1,&sh,band);
            let mut g=(segment::<f64>((lift(a0),lift(a1))), segment::<f64>((lift(b0),lift(b1))));
            let ev=events(&g.0,&g.1,band);
            let rl=run_len((a0,a1),(b0,b1),eps).min(run_len((b0,b1),(a0,a1),eps))/eps;
            for (s,o,nn) in [("f64",&of,&nf),("Int",&oi,&ni)] {
                let key = format!("{s} old {:8} new {:12}", kind(o), kind(nn)) + ev;
                let c = cells.entry(key).or_insert((0,vec![],f64::MAX,0.0));
                c.0+=1; c.2=c.2.min(d); c.3=c.3.max(d);
                let q=runs.entry(kind(o)+">"+&kind(nn)+" "+ev).or_insert((f64::MAX,0.0f64)); q.0=q.0.min(rl); q.1=q.1.max(rl);
                if kind(o)!=kind(nn) && c.1.len()<3 { c.1.push(format!("ε{eps:e} dist {d:.3}ε run {rl:.1}ε {what} | {o} / {nn}")); }
            }
            if kind(&nf)!=kind(&nfr) { let c=cells.entry("order: new f64 parts by order".into()).or_insert((0,vec![],f64::MAX,0.0)); c.0+=1; if c.1.len()<3 {c.1.push(format!("{what} {nf} / {nfr}"));} }
        }
    }
    println!("==== {label}");
    for (k,(lo,hi)) in runs { println!("RUN {k:40} run within ε, /ε: [{lo:.3}, {hi:.3e}]"); }
    for (k,(c,ex,lo,hi)) in cells { println!("{k:40} {c:7}  dist/ε [{lo:.3}, {hi:.3}]"); for e in ex { println!("        {e}"); } }
}

fn frame(r: &mut Rng) -> (V,V,V,V) { let x=[r.range(-2.0,2.0),r.range(-2.0,2.0),r.range(-2.0,2.0)]; let a=unit(r); let mut w=cross(a,unit(r)); while norm(w)<0.1 {w=cross(a,unit(r));} let w=w.map(|q|q/norm(w)); (x,a,w,cross(a,w)) }
fn place(r: &mut Rng, eps: f64, len: f64) -> f64 { let t = r.unit(); let near = if r.unit()<0.5 { r.range(-3.0,30.0)*eps } else { r.range(-0.2,0.5)*len }; if t<0.5 { near } else { len-near } }

#[test] fn d_skew_near_the_band() { run("crossing/skew", 6000, |r, eps| {
    let (x,a,w,n)=frame(r); let phi=r.log_uniform(1e-3,1.57); let g=if r.unit()<0.3 {0.0} else {r.range(0.0,20.0)*eps};
    let (la,lb)=(r.log_uniform(1e-2,3.0),r.log_uniform(1e-2,3.0)); let (sa,sb)=(place(r,eps,la),place(r,eps,lb));
    let b=add(a.map(|q|q*phi.cos()),w,phi.sin()); let y=add(x,n,g);
    (add(x,a,-sa),add(x,a,la-sa),add(y,b,-sb),add(y,b,lb-sb),vec![],format!("φ{phi:.3e} g{:.2}ε la{la:.3} lb{lb:.3} sa {:.2}ε sb {:.2}ε (to end {:.2}ε {:.2}ε)",g/eps,sa/eps,sb/eps,(la-sa)/eps,(lb-sb)/eps)) }); }
#[test] fn d_shallow() { run("shallow (φ·len near the band)", 6000, |r, eps| {
    let (x,a,w,n)=frame(r); let (la,lb)=(r.log_uniform(1e-2,3.0),r.log_uniform(1e-2,3.0)); let phi=r.log_uniform(0.1*eps/la.max(lb),1e4*eps/la.min(lb)); let g=if r.unit()<0.3 {0.0} else {r.range(0.0,20.0)*eps};
    let (sa,sb)=(r.range(-0.5,1.5)*la,r.range(-0.5,1.5)*lb);
    let b=add(a.map(|q|q*phi.cos()),w,phi.sin()); let y=add(x,n,g);
    (add(x,a,-sa),add(x,a,la-sa),add(y,b,-sb),add(y,b,lb-sb),vec![],format!("φ·min {:.2}ε φ·max {:.2}ε g{:.2}ε la{la:.3} lb{lb:.3} sa/la {:.3} sb/lb {:.3}",phi*la.min(lb)/eps,phi*la.max(lb)/eps,g/eps,sa/la,sb/lb)) }); }
#[test] fn d_parallel() { run("parallel (offset and overlap near the band)", 6000, |r, eps| {
    let (x,a,w,_)=frame(r); let (la,lb)=(r.log_uniform(1e-2,3.0),r.log_uniform(1e-2,3.0)); let off=r.range(0.0,15.0)*eps*if r.unit()<0.3 {0.0} else {1.0};
    let ov=if r.unit()<0.6 {r.range(-15.0,40.0)*eps} else {r.range(0.0,1.0)*la};
    let b0=add(add(x,a,la-ov),w,off); let b1=add(b0,a,lb);
    let (b0,b1)=if r.unit()<0.5 {(b0,b1)} else {(b1,b0)};
    (x,add(x,a,la),b0,b1,vec![],format!("off {:.2}ε overlap {:.2}ε la{la:.3} lb{lb:.3}",off/eps,ov/eps)) }); }
#[test] fn d_shared_vertex() { run("sharing a vertex", 6000, |r, eps| {
    let (x,a,w,_)=frame(r); let (la,lb)=(r.log_uniform(1e-2,3.0),r.log_uniform(1e-2,3.0));
    let mut phi=r.log_uniform(0.1*eps/la.max(lb),1.57); if r.unit()<0.3 {phi=3.141592653589793-phi;}
    let b=add(a.map(|q|q*phi.cos()),w,phi.sin());
    (x,add(x,a,la),x,add(x,b,lb),vec![(0,0)],format!("φ{phi:.4e} φ·min {:.2}ε φ·max {:.2}ε la{la:.3} lb{lb:.3}",phi*la.min(lb)/eps,phi*la.max(lb)/eps)) }); }
#[test] fn d_shared_both() { run("sharing both vertices", 3000, |r, eps| {
    let (x,a,_,_)=frame(r); let la=r.log_uniform(1e-2,3.0); let y=add(x,a,la);
    let rev=r.unit()<0.5; if rev {(x,y,y,x,vec![(0,1),(1,0)],"rev".into())} else {(x,y,x,y,vec![(0,0),(1,1)],"fwd".into())} }); }
#[test] fn d_long_far() { run("long and far out", 4000, |r, eps| {
    let (_,a,w,n)=frame(r); let x=[r.range(-1e4,1e4),r.range(-1e4,1e4),r.range(-1e4,1e4)]; let (la,lb)=(r.log_uniform(1.0,1e4),r.log_uniform(1.0,1e4)); let phi=if r.unit()<0.3 {0.0} else {r.log_uniform(1e-10,1.57)};
    let (sa,sb)=(r.range(-0.2,1.2)*la,r.range(-0.2,1.2)*lb); let g=if r.unit()<0.6 {0.0} else {r.range(0.0,20.0)*eps};
    let b=add(a.map(|q|q*phi.cos()),w,phi.sin()); let y=add(x,n,g);
    (add(x,a,-sa),add(x,a,la-sa),add(y,b,-sb),add(y,b,lb-sb),vec![],format!("φ{phi:.3e} g{:.2}ε la{la:.3} lb{lb:.3} sa/la {:.3} sb/lb {:.3}",g/eps,sa/la,sb/lb)) }); }
/// Two edges leaving one stored vertex, by where the bend's rise over each stands to the band.
#[test] fn e_shared_vertex_table() {
    let eps = 1e-9; let band = Band::new(eps, 10.0*eps).unwrap();
    let rises = [0.3, 0.9, 1.5, 3.0, 8.0, 12.0, 15.0, 25.0, 60.0, 1e3, 1e5];
    for (fold, name) in [(true, "folded back (angle phi between them)"), (false, "running on (bend phi)")] {
        println!("TABLE {name}: rise over the shorter / over the longer, in eps: old -> new(short first), new(long first)");
        for lo in rises { for ratio in [1.0, 3.0, 20.0, 300.0] {
            let short = 0.01; let phi = lo*eps/short; let long = short*ratio;
            if phi > 1.0 { continue; }
            let c = if fold { phi.cos() } else { -phi.cos() };
            let mk = |l: f64, d: V| (([0.3,0.2,0.1]), add([0.3,0.2,0.1], d, l));
            let mut keys = slotmap::SlotMap::<PointKey, ()>::with_key();
            let k: Vec<_> = (0..3).map(|_| keys.insert(())).collect();
            let (a,b) = (mk(short,[1.0,0.0,0.0]), mk(long,[c,phi.sin(),0.0]));
            let (mut ea, mut eb) = (segment::<f64>((lift(a.0),lift(a.1))), segment::<f64>((lift(b.0),lift(b.1))));
            ea.points=[Some(k[0]),Some(k[1])]; eb.points=[Some(k[0]),Some(k[2])];
            println!("  {lo:>7} / {:>9.1}   {} -> {} , {}   far end of short: {}", lo*ratio, old(&ea,&eb,band), new(&ea,&eb,&[(0,0)],band), new(&eb,&ea,&[(0,0)],band),
              match on_edge_interior_reading(ea.p1,&eb,band,&mut Vec::new()) {Some(Some(_))=>"on",Some(None)=>"off",None=>"in band"});
        } }
    }
}
/// A segment beside a longer one it lies wholly within the zero of, away from both its ends.
#[test] fn e_short_inside_long() {
    let eps = 1e-9; let band = Band::new(eps, 10.0*eps).unwrap();
    println!("TABLE short (0.01 m) lying within the zero of a long one that leaves it");
    for rise in [0.0, 0.3, 0.6, 0.9, 1.3] { for ratio in [3.0, 20.0, 300.0] { for off in [0.0, 0.5] {
        let phi = rise*eps/0.01; let l = 0.01*ratio;
        let d: V = [phi.cos(), phi.sin(), 0.0]; let m: V = [0.003, 0.0, off*eps];
        let (a,b) = (([0.0;3],[0.01,0.0,0.0]), (add(m,d,-0.5*l), add(m,d,0.5*l)));
        let (ea, eb) = (segment::<f64>((lift(a.0),lift(a.1))), segment::<f64>((lift(b.0),lift(b.1))));
        println!("  rise over short {rise}, over long half {:.1}, offset {off}: {} -> {} , {}", rise*ratio/2.0, old(&ea,&eb,band), new(&ea,&eb,&[],band), new(&eb,&ea,&[],band));
    } } }
    println!("TABLE collinear overlap w eps long");
    for w in [0.5,1.5,5.0,9.0,10.5,12.0,15.0,18.0,19.5,20.5,25.0,40.0] {
        let (a,b) = (([0.0;3],[0.5,0.0,0.0]), ([0.5-w*eps,0.0,0.0],[1.0,0.0,0.0]));
        let (ea, eb) = (segment::<f64>((lift(a.0),lift(a.1))), segment::<f64>((lift(b.0),lift(b.1))));
        println!("  w {w}: {} -> {} , {}", old(&ea,&eb,band), new(&ea,&eb,&[],band), new(&eb,&ea,&[],band));
    }
    println!("TABLE parallel lines h eps apart, bend phi over a metre");
    for h in [9.5,10.05,10.5,11.0,12.0,15.0] { for tilt in [0.0,0.3,0.9,1.5] {
        let (a,b) = (([0.0;3],[1.0,0.0,0.0]), ([0.2,-tilt*0.5*eps,h*eps],[1.2,tilt*0.5*eps,h*eps]));
        let (ea, eb) = (segment::<f64>((lift(a.0),lift(a.1))), segment::<f64>((lift(b.0),lift(b.1))));
        println!("  h {h} tilt·len {tilt}: {} -> {}", old(&ea,&eb,band), new(&ea,&eb,&[],band));
    } }
}
