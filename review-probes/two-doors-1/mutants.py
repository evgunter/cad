import sys
ROOT=''  # run from the repository root
def rep(path, old, new, count=1):
    p = ROOT + path
    s = open(p).read()
    assert s.count(old)>=1, (path, old[:60])
    assert count==0 or s.count(old)==count, (path, old[:60], s.count(old))
    open(p,'w').write(s.replace(old,new))
M={}
# M1: a projection that demotes an approximating surface to its fit
M['M1']=lambda: rep('crates/geom/src/scalar_lift.rs',
 """            Surface::Approx(a) => Surface::Approx(std::sync::Arc::new(ApproxSurface::new(
                a.spec_at(|x| w.of(x)),
            ))),""",
 """            Surface::Approx(a) => Surface::Nurbs(std::sync::Arc::new(
                ApproxSurface::new(a.spec_at(|x| w.of(x))).fit().clone(),
            )),""")
# M3: an inclusion into a dual
M['M3']=lambda: rep('crates/geom-core/src/lift.rs',
 """impl InclusionTarget for Interval {""",
 """impl inclusion_seal::Sealed for crate::Dual64 {}
impl InclusionTarget for crate::Dual64 {
    fn point(x: f64) -> Self {
        crate::Dual64::new(x, 0.0)
    }
}

impl InclusionTarget for Interval {""")
# M4: a bracket read that decides (an enclosure read as its middle's point)
M['M4']=lambda: rep('crates/geom-core/src/interval.rs',
 """    fn bracket_read(self) -> Interval {
        self
    }""",
 """    fn bracket_read(self) -> Interval {
        if self.is_certified() {
            <Interval as crate::Real>::from_f64(0.5 * (self.0.lo() + self.0.hi()))
        } else {
            self
        }
    }""")
# M5: a certified-point read that answers a wide value's lower end
M['M5']=lambda: rep('crates/geom-core/src/lift.rs',
 """            None => {
                self.0.set(true);
                f64::NAN
            }""",
 """            None => {
                self.0.set(true);
                x.certified_bracket().map_or(f64::NAN, |(lo, _)| lo)
            }""")
# M6: the signed-zero fold skips an axis
M['M6']=lambda: rep('crates/geom-core/src/linalg/rigid_motion.rs',
 """            w: self.w.signed_zeros_folded(),
        }""",
 """            w: self.w,
        }""")
# M8: a certificate given a projection
M['M8']=lambda: rep('crates/geom/src/scalar_lift.rs',
 """included!(
    Curve3<f64>,""",
 """impl MapScalar<f64> for crate::OffsetCertificate {
    type At<U: Real> = crate::OffsetCertificate;
    fn walked<W: Walk<f64>>(&self, _: &W) -> crate::OffsetCertificate {
        *self
    }
}
impl geom_core::scalar_map::Included for crate::OffsetCertificate {}

included!(
    Curve3<f64>,""")
# M10 (the bracketed carry made the identity) retired with `NurbsCurve3<Interval>::bracketed`
# in the fix pass: the net's one bracket read is `read_brackets`, the identity at Interval.
# M11: the read_brackets at f64 through from_certified's poison rule dropped: a NaN read as [0,0]
M['M11']=lambda: rep('crates/geom-core/src/real.rs',
 """        <crate::Interval as crate::lift::InclusionTarget>::point(self)""",
 """        <crate::Interval as crate::lift::InclusionTarget>::point(if self.is_nan() { 0.0 } else { self })""")
for m in sys.argv[1:]:
    M[m]()
    print('applied', m)
