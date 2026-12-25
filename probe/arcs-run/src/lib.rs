pub use core::f64::consts::{PI,TAU};
use geom::{Curve3,StoresFoot,Frame,Ellipse};
use geom_core::{Point3,Real,Size,Vec3};
pub struct Rng(pub u64);
impl Rng{ pub fn next(&mut self)->u64{ self.0=self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z=self.0; z=(z^(z>>30)).wrapping_mul(0xBF58476D1CE4E5B9); z=(z^(z>>27)).wrapping_mul(0x94D049BB133111EB); z^(z>>31)}
 pub fn u(&mut self)->f64{(self.next()>>11) as f64/(1u64<<53) as f64}
 pub fn r(&mut self,a:f64,b:f64)->f64{a+(b-a)*self.u()}
 pub fn lg(&mut self,a:f64,b:f64)->f64{(self.r(a.ln(),b.ln())).exp()}
 pub fn n(&mut self,k:usize)->usize{(self.next()%k as u64) as usize}
 pub fn pick(&mut self,v:&[f64])->f64{v[self.n(v.len())]}}
/// ellipse a (u) by b (v); q quarter turns of naming, down sense, offsets.
#[derive(Clone,Copy,Debug)]
pub struct Con{pub a:f64,pub b:f64,pub t0:f64,pub q:i32,pub down:bool,pub c:[f64;3],pub tilt:f64,pub da:f64}
pub fn build<T:StoresFoot>(c:&Con)->Curve3<T>{ let k=T::from_f64;
 let ang=c.t0+PI/2.0*c.q as f64;
 let (sx,cx)=if c.t0==0.0 {[(0.,1.),(1.,0.),(0.,-1.),(-1.,0.)][c.q as usize]} else {ang.sin_cos()};
 let s=if c.down{-1.0}else{1.0};
 // axis tilted about u
 let u=Vec3::new(k(cx),k(sx),k(0.));
 let (ts,tc)=c.tilt.sin_cos();
 let ax=Vec3::new(k(sx*ts*s),k(-cx*ts*s),k(tc*s));
 let o=Point3::new(k(c.c[0]),k(0.25+c.c[1]),k(c.c[2]));
 let (a,b)=if c.q%2==0{(c.a+c.da,c.b+c.da)}else{(c.b+c.da,c.a+c.da)};
 if a==b { Curve3::circle(o,ax,Size::fixture(k(a)),u)} else {Curve3::Ellipse(Ellipse::new(Frame::new(o,ax,u),Size::fixture(k(a)),Size::fixture(k(b))))}}
/// theta interval to own parameters
pub fn own(c:&Con,(l,h):(f64,f64))->(f64,f64){let o=c.t0+PI/2.0*c.q as f64; if c.down{(o-h,o-l)}else{(l-o,h-o)}}
pub fn theta(c:&Con,p:f64)->f64{let o=c.t0+PI/2.0*c.q as f64; if c.down{o-p}else{p+o}}
pub fn len(a:f64,b:f64,l:f64,h:f64)->f64{ if h<=l {return -( {let m=0.5*(l+h); ((a*m.sin()).powi(2)+(b*m.cos()).powi(2)).sqrt()})*(l-h)}
 let n=if h-l<1e-4{1}else{200}; let w=(h-l)/n as f64; (0..n).map(|i|{let m=l+(i as f64+0.5)*w; ((a*m.sin()).powi(2)+(b*m.cos()).powi(2)).sqrt()*w}).sum()}
/// overlaps (lo,hi) incl. slightly negative ones
pub fn overlaps(a:(f64,f64),b:(f64,f64))->Vec<(f64,f64)>{(-60..=60).map(|k|k as f64*TAU).map(|s|(a.0.max(b.0+s),a.1.min(b.1+s))).filter(|x|x.1>x.0).collect()}
