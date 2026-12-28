//! Reviewer probes for PR 11970: shared geometry of prisms built from a
//! profile of lines and arcs, known in closed form, independent of the kernel.
#![allow(clippy::all)]

pub type V3 = [f64; 3];
pub fn sub(a: V3, b: V3) -> V3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn add(a: V3, b: V3) -> V3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn mul(a: V3, s: f64) -> V3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: V3, b: V3) -> f64 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: V3, b: V3) -> V3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn norm(a: V3) -> f64 { dot(a,a).sqrt() }
pub fn unit(a: V3) -> V3 { mul(a, 1.0/norm(a)) }

/// A profile segment from `a` to `b` with DXF bulge.
#[derive(Clone, Copy, Debug)]
pub struct Seg { pub a: (f64,f64), pub b: (f64,f64), pub bulge: f64 }

impl Seg {
    pub fn chord(&self) -> f64 { ((self.b.0-self.a.0).powi(2)+(self.b.1-self.a.1).powi(2)).sqrt() }
    /// centre, radius, sigma (+1 ccw, -1 cw)
    pub fn circle(&self) -> Option<((f64,f64), f64, f64)> {
        if self.bulge == 0.0 { return None; }
        let c = self.chord();
        let d = ((self.b.0-self.a.0)/c, (self.b.1-self.a.1)/c);
        let nl = (-d.1, d.0);
        let off = c*(1.0-self.bulge*self.bulge)/(4.0*self.bulge);
        let m = ((self.a.0+self.b.0)/2.0, (self.a.1+self.b.1)/2.0);
        let ctr = (m.0+nl.0*off, m.1+nl.1*off);
        let r = c*(1.0+self.bulge*self.bulge)/(4.0*self.bulge.abs());
        Some((ctr, r, self.bulge.signum()))
    }
    /// The point at arclength `s` from `a` (`from_a`) or back from `b`.
    pub fn at(&self, s: f64, from_a: bool) -> (f64,f64) {
        match self.circle() {
            None => {
                let c = self.chord();
                let d = ((self.b.0-self.a.0)/c, (self.b.1-self.a.1)/c);
                if from_a { (self.a.0+d.0*s, self.a.1+d.1*s) } else { (self.b.0-d.0*s, self.b.1-d.1*s) }
            }
            Some((ctr, r, sg)) => {
                let p = if from_a { self.a } else { self.b };
                let th = (p.1-ctr.1).atan2(p.0-ctr.0);
                let th = if from_a { th + sg*s/r } else { th - sg*s/r };
                (ctr.0+r*th.cos(), ctr.1+r*th.sin())
            }
        }
    }
    /// Unit tangent leaving `a` along the segment, or leaving `b` backward.
    pub fn leave(&self, from_a: bool) -> (f64,f64) {
        match self.circle() {
            None => {
                let c = self.chord();
                let d = ((self.b.0-self.a.0)/c, (self.b.1-self.a.1)/c);
                if from_a { d } else { (-d.0, -d.1) }
            }
            Some((ctr, r, sg)) => {
                let p = if from_a { self.a } else { self.b };
                let rad = ((p.0-ctr.0)/r, (p.1-ctr.1)/r);
                // ccw tangent
                let t = (-rad.1, rad.0);
                let s = if from_a { sg } else { -sg };
                (t.0*s, t.1*s)
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Profile { pub pts: Vec<((f64,f64), f64)> }

impl Profile {
    pub fn n(&self) -> usize { self.pts.len() }
    pub fn seg(&self, i: usize) -> Seg {
        let n = self.n();
        Seg { a: self.pts[i%n].0, b: self.pts[(i+1)%n].0, bulge: self.pts[i%n].1 }
    }
    /// Whether `(x, y)` is inside the region.
    pub fn inside(&self, p: (f64,f64)) -> bool {
        let n = self.n();
        let mut c = false;
        for i in 0..n {
            let (a, b) = (self.pts[i].0, self.pts[(i+1)%n].0);
            if (a.1 > p.1) != (b.1 > p.1) {
                let x = a.0 + (p.1-a.1)*(b.0-a.0)/(b.1-a.1);
                if p.0 < x { c = !c; }
            }
        }
        for i in 0..n {
            let s = self.seg(i);
            if let Some((ctr, r, sg)) = s.circle() {
                let inside_circle = (p.0-ctr.0).powi(2)+(p.1-ctr.1).powi(2) < r*r;
                // side of chord: left > 0
                let left = (s.b.0-s.a.0)*(p.1-s.a.1) - (s.b.1-s.a.1)*(p.0-s.a.0);
                // ccw arc (bulge>0) lies right of chord
                let arc_side = if sg > 0.0 { left < 0.0 } else { left > 0.0 };
                // minor arcs only (|bulge| <= 1)
                if inside_circle && arc_side { c = !c; }
            }
        }
        c
    }
    pub fn area(&self) -> f64 {
        let n = self.n();
        let mut a = 0.0;
        for i in 0..n {
            let (p, q) = (self.pts[i].0, self.pts[(i+1)%n].0);
            a += 0.5*(p.0*q.1 - q.0*p.1);
            let s = self.seg(i);
            if let Some((_, r, sg)) = s.circle() {
                let th = 4.0*s.bulge.abs().atan();
                a += sg*0.5*r*r*(th - th.sin());
            }
        }
        a
    }
}

pub fn profiles() -> Vec<(&'static str, Profile)> {
    let p = |v: &[((f64,f64), f64)]| Profile { pts: v.to_vec() };
    vec![
        ("L", p(&[((0.0,0.0),0.0),((4.0,0.0),0.0),((4.0,3.0),0.0),((2.0,3.0),0.0),((2.0,1.0),0.0),((0.0,1.0),0.0)])),
        ("tri", p(&[((0.0,0.0),0.0),((3.0,0.5),0.0),((1.0,2.5),0.0)])),
        // a stadium end: the arc is tangent to both long sides
        ("stadium", p(&[((0.0,0.0),0.0),((3.0,0.0),1.0),((3.0,2.0),0.0),((0.0,2.0),0.0)])),
        // arcs bulging out and in
        ("lens", p(&[((0.0,0.0),0.3),((3.0,0.0),0.0),((3.5,2.0),-0.25),((0.5,2.5),0.0)])),
        // an L whose inner corner's sides are arcs (reflex corner between arcs)
        ("arcL", p(&[((0.0,0.0),0.0),((4.0,0.0),0.0),((4.0,3.0),0.0),((2.0,3.0),0.2),((2.0,1.0),-0.2),((0.0,1.0),0.0)])),
        // a dart: a reflex corner of 300 degrees
        ("dart", p(&[((0.0,0.0),0.0),((2.0,1.0),0.0),((0.0,2.0),0.0),((0.6,1.0),0.0)])),
        // a concave arc ending tangent to a line: a straight corner on the cap, concave
        ("cove", p(&[((0.0,-1.0),0.0),((4.0,-1.0),0.0),((4.0,2.0),0.0),((3.0,2.0),0.0),((3.0,1.0),-1.0),((1.0,1.0),0.0),((1.0,2.0),0.0),((0.0,2.0),0.0)])),
    ]
}
