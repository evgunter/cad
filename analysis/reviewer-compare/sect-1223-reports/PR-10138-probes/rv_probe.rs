#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used)]
use super::locate::{SpanLocate, poison_from};
use super::knots::{KnotVector, Span};
use super::compose::*;
use crate::{Interval, Dual, Sym, Real};
use crate::interval::certification::Certification;
fn old<T: SpanLocate>(window:&[T], span: Span<'_>, held:&[T], ends:(f64,f64), he:(T,T))->Vec<T>{
    let p = span.degree();
    let knots = span.knots_f64_interim().knots();
    let (lo, hi) = (knots[span.index()], knots[span.index() + 1]);
    let inside = |x: f64| lo <= x && x <= hi;
    if window.len() != p + 1 || held.len() != knots.len() || !inside(ends.0) || !inside(ends.1) {
        let poison = window.first().map_or_else(|| T::from_f64(f64::NAN), |&c| poison_from(c));
        return vec![poison; p + 1];
    }
    let first = span.first_control();
    (0..=p).map(|k| {
        let mut d = window.to_vec();
        for r in 1..=p {
            let u = if r <= p - k { he.0 } else { he.1 };
            for i in (r..=p).rev() {
                let (lo, hi) = (held[first + i], held[first + i + p + 1 - r]);
                let alpha = (u - lo) / (hi - lo);
                d[i] = d[i - 1] * (T::one() - alpha) + d[i] * alpha;
            }
        }
        d[p]
    }).collect()
}
struct R(u64);
impl R { fn u(&mut self)->u64{ self.0^=self.0<<13; self.0^=self.0>>7; self.0^=self.0<<17; self.0 }
 fn f(&mut self)->f64{ (self.u()>>11) as f64/(1u64<<53) as f64 } fn n(&mut self,n:usize)->usize{(self.u()%n as u64) as usize}}
fn kv(r:&mut R,p:usize)->KnotVector{
    let mut k=vec![0.0;p+1]; let mut x=0.0;
    for _ in 0..r.n(5){ x+=[0.3,1.0,1e-9,7.0][r.n(4)]*(0.1+r.f()); for _ in 0..1+r.n(p){k.push(x);} }
    x+=0.2+r.f(); k.extend(vec![x;p+1]); KnotVector::clamped(k,p).unwrap() }
fn run<T: SpanLocate>(mk: impl Fn(&mut R,f64)->T, bits: impl Fn(T)->String, seed:u64)->usize{
    let mut r=R(seed); let mut n=0;
    for _ in 0..3000 { let p=1+r.n(6); let k=kv(&mut r,p);
        let bp:Vec<f64>=k.breakpoints().collect(); let j=r.n(bp.len()-1); let (a,b)=(bp[j],bp[j+1]);
        let span=k.span_at(a).unwrap();
        let mut held:Vec<T>=k.knots().iter().map(|&x|mk(&mut r,x)).collect();
        let mut pick=|r:&mut R| match r.n(6){0=>a,1=>b,2=>a.next_up(),3=>if r.n(8)==0{b+1.0}else{b.next_down()},_=>a+(b-a)*r.f()};
        let ends=(pick(&mut r),pick(&mut r)); let he=(mk(&mut r,ends.0),mk(&mut r,ends.1));
        if r.n(20)==0 {held.pop();}
        let mut rows:[Vec<T>;4]=core::array::from_fn(|_|(0..=p).map(|_|{let v=(r.f()-0.5)*[1.0,1e8,1e-8,0.0][r.n(4)]; mk(&mut r,v)}).collect());
        if r.n(4)==0 { let c=r.n(4); match r.n(4){0=>{rows[c].pop();}1=>{rows[c].clear();}2=>{let i=r.n(p+1);let v=rows[c][i];rows[c][i]=poison_from(v);} _=>{let v=rows[c][0];rows[c].push(v);}} }
        let new=T::restrict_windows(rows.each_ref().map(Vec::as_slice),span,&held,ends,he);
        for c in 0..4 { let o=old(&rows[c],span,&held,ends,he);
            let (x,y):(Vec<_>,Vec<_>)=(new[c].iter().map(|&v|bits(v)).collect(),o.iter().map(|&v|bits(v)).collect());
            assert_eq!(x,y,"p={p} ends={ends:?} ch {c}"); n+=1; }
    } n }
#[test]
fn rv_windows(){
    println!("f64 {}",run::<f64>(|_,x|x,|v|format!("{:x}",v.to_bits()),3));
    println!("dual {}",run::<Dual<f64>>(|r,x|Dual{value:x,deriv:r.f()-0.5},|v|format!("{:x} {:x}",v.value.to_bits(),v.deriv.to_bits()),5));
    println!("dualI {}",run::<Dual<Interval>>(|r,x|Dual{value:Interval::point(x),deriv:Interval::from_bounds(-r.f(),r.f())},|v|format!("{:?} {:?}",v.value.repr_bits(),v.deriv.repr_bits()),7));
    let b=crate::SymBudget{max_terms:64,max_degree:8};
    let _=crate::sym::with_session(b,||println!("sym {}",run::<Sym<f64>>(|_,x|Sym::<f64>::from_f64(x),|v|format!("{:?} {:?}",v.node(),v.structure_bracket()),9)));
}
#[cfg(feature="probe")]
#[test]
fn rv_windows_probe(){ use crate::k_stats::Probe; println!("probe {}",run::<Probe>(|_,x|Probe::from_f64(x),|v|format!("{:?}",v),11)); }

// cut == direct on random nets, cuts at knots, repeated, outside, ulp away
fn ib(x:Interval)->(u64,u64,u8){x.repr_bits()}
fn sb(s:&BernsteinSpans)->String{format!("{:?} {:?}",s.breaks().iter().map(|b|b.to_bits()).collect::<Vec<_>>(),s.spans().iter().map(|r|r.iter().map(|&x|ib(x)).collect::<Vec<_>>()).collect::<Vec<_>>())}
#[test]
fn rv_cut(){
    let mut r=R(77); let at=Interval::point; let mut n=0;
    for _ in 0..1500 { let p=1+r.n(5); let k=kv(&mut r,p); let c=k.control_count();
        let w:Vec<f64>=(0..c).map(|_|[1.0,1.0+r.f(),1e6*r.f()+1e-3,1e-6][r.n(4)]).collect();
        let mut xs:Vec<Vec<Interval>>=(0..3).map(|_|(0..c).map(|_|{let v=r.f()-0.5; Interval::from_bounds(v,v+[0.0,1e-9][r.n(2)])}).collect()).collect();
        if r.n(5)==0 { let i=r.n(c); xs[r.n(3)][i]=crate::test_support::refused_point(0.3); }
        if r.n(9)==0 { let i=r.n(c); xs[r.n(3)][i]=at(f64::NAN); }
        let bp:Vec<f64>=k.breakpoints().collect();
        let end=*bp.last().unwrap();
        let mut cuts:Vec<f64>=vec![]; for _ in 0..r.n(8){ let q=bp[r.n(bp.len())]; let v=match r.n(8){0=>q,1=>q.next_up(),2=>q.next_down(),3=>-1.0,4=>end+1.0,5=>f64::NAN,_=>end*r.f()}; cuts.push(v); if r.n(3)==0{cuts.push(v);} }
        let data=CurveCertData::new(&k,&w,&xs).unwrap(); let cd=data.clone().with_breaks(&cuts);
        let whole=HomogeneousSpans::of(&data).unwrap(); let direct=HomogeneousSpans::of(&cd).unwrap();
        for f in [CanonicalSurface::Plane,CanonicalSurface::Cylinder{radius:at(0.4)},CanonicalSurface::Sphere{radius:at(0.6)},CanonicalSurface::Cone{cos2:at(0.7),sin2:at(0.3)},CanonicalSurface::Torus{major:at(0.5),minor:at(0.2)}]{
            let (rows,form)=whole.cut(&whole.composite(&f),&cd,&f).unwrap(); let want=canonical_composite(&cd,&f).unwrap();
            assert_eq!(sb(&form.num),sb(&want.num)); assert_eq!(sb(&form.den),sb(&want.den));
            for j in 0..want.num.spans().len()+1 { let q=|h:&HomogeneousSpans|h.controls(j).iter().map(|(c,w)|[c.x,c.y,c.z,*w].map(ib)).collect::<Vec<_>>(); assert_eq!(q(&rows),q(&direct)); }
            n+=1;
        } }
    println!("cut {n}");
}
// misuse: a value already cut; a foreign form; foreign data
#[test]
fn rv_misuse(){
    let k=KnotVector::clamped(vec![0.,0.,0.5,1.,1.],1).unwrap(); let w=[1.0;3]; let at=Interval::point;
    let xs=vec![vec![at(0.),at(1.),at(5.)],vec![at(0.);3],vec![at(1.),at(2.),at(9.)]];
    let d=CurveCertData::new(&k,&w,&xs).unwrap(); let s=CanonicalSurface::Plane;
    let first=[0.25]; let d1=d.clone().with_breaks(&first); let second=[0.25,0.75]; let d2=d.clone().with_breaks(&second);
    let _=&d2; let third=[0.25]; let d3=d.clone().with_breaks(&third);
    let cut1=HomogeneousSpans::of(&d1).unwrap();
    let got=cut1.cut(&cut1.composite(&s),&d3,&s).unwrap(); let want=canonical_composite(&d3,&s).unwrap();
    let show=|b:&BernsteinSpans|format!("{:?}",b.spans().iter().map(|r|r.iter().map(|x|{use crate::Bounds;(x.lo(),x.hi(),x.is_certified())}).collect::<Vec<_>>()).collect::<Vec<_>>());
    println!("CUT OF A CUT got  {}\n             want {}",show(&got.1.num),show(&want.num));
    let whole=HomogeneousSpans::of(&d).unwrap();
    let cyl=CanonicalSurface::Cylinder{radius:at(1.0)};
    let got=whole.cut(&whole.composite(&cyl),&d1,&s).unwrap();
    println!("FOREIGN FORM degree {} got {}",got.1.num.degree(),show(&got.1.num));
}
