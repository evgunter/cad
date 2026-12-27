"""python3 review/mutants2.py : the mutants of the second fix pass, each behind MUT=n; git checkout crates puts it back."""
B='crates/geom-brep/src/'; P=B+'props/'
C=P+'curved/spheroid/carried.rs'; L=P+'curved/spheroid/aslant.rs'; S=P+'curved/spheroid.rs'; R=P+'quad/spheroid_rim.rs'; V=P+'curved.rs'; A=P+'curved/spheroid/apart.rs'
m='crate::mt(%d)'
ms=[
(2,C,"stray: image.off_the_circle(&frame, height, great.radius),","stray: if crate::mt(2) { T::zero() } else { image.off_the_circle(&frame, height, great.radius) },"),
(4,C,"+ x.dot(y).abs();","+ if crate::mt(4) { T::zero() } else { x.dot(y).abs() };"),
(5,C,"T::from_f64(8.0) * steep","T::from_f64(if crate::mt(5) { 0.0 } else { 8.0 }) * steep"),
(8,C,"flux: (two * self.ratio() * a * strips).left_out(),","flux: (two * self.ratio() * a * strips * T::from_f64(if crate::mt(8) { 0.25 } else { 1.0 })).left_out(),"),
(9,S,"(read + (rate * long).left_out(), long.sqrt())","(if crate::mt(9) { read } else { read + (rate * long).left_out() }, long.sqrt())"),
(10,S,"let aside = T::tau() *","let aside = (if crate::mt(10) { T::one() } else { T::tau() }) *"),
(14,R,"let (g, left) = side.kernel(ratio, whole, height.jet(trig));","let side = if crate::mt(14) { Side::of(height.jet(trig).0[0]) } else { side };\n        let (g, left) = side.kernel(ratio, whole, height.jet(trig));"),
(15,R,"let rest = rest + pt(left)","let rest = rest + pt(if crate::mt(15) { 0.0 } else { left })"),
(41,C,"        self.n + self.n.cross(","        if crate::mt(41) { return self.n; }\n        if crate::mt(40) { return self.p.cross(self.q); }\n        self.n + self.n.cross("),
(42,C,"n: n + lean *","n: if crate::mt(42) { n } else { n + lean *"),
(42,C,"((T::one() - self.ratio()) / self.ratio()),","((T::one() - self.ratio()) / self.ratio()) },"),
(43,A,"let least = self.radius.get() * self.ratio().min(T::one());\n        self.side_of(between","let least = if crate::mt(43) { self.radius.get() } else { self.radius.get() * self.ratio().min(T::one()) };\n        self.side_of(between"),
(44,A,"by.part_once(p, q, at, band)?;","if !crate::mt(44) { by.part_once(p, q, at, band)?; }"),
(45,A,"if on(p, q) || on(q, p) {","if !crate::mt(45) && (on(p, q) || on(q, p)) {"),
(46,A,"let left = T::tau() -","let left = if crate::mt(46) { T::tau() } else { T::zero() } + T::tau() -"),
(47,A,"if within(&p) {","if crate::mt(47) || within(&p) {"),
(48,A,"for _ in 0..NARROWED {","for _ in 0..(if crate::mt(48) { 1 } else { NARROWED }) {"),
(49,L,"run.charge_entry(pairs * W_PAIR);","if !crate::mt(49) { run.charge_entry(pairs * W_PAIR); }"),
(50,S,"let area = match rectangle {","let old = crate::mt(50);\n        let poles = if old { poles - slack.area } else { poles };\n        let area = match rectangle {"),
(50,S,"(parts * aside).left_out() + slack.area;","(parts * aside).left_out() + if old { T::zero() } else { slack.area };"),
(50,S,"+ slack.flux,\n            area,","+ slack.flux,\n            area: if old { area + slack.area } else { area },"),
(51,A,"T::from_f64(2.0) * self.radius * (self.half","T::from_f64(if crate::mt(51) { 1.0 } else { 2.0 }) * self.radius * (self.half"),
(52,A,"/ rate.max(over.abs())","/ if crate::mt(52) { rate } else { rate.max(over.abs()) }"),
(53,A,"(Some(_), Some(_)) if p[0] != p[1] => None,","(Some(_), Some(_)) if p[0] != p[1] || crate::mt(53) => None,"),
(54,A,"leaves.select_le_zero((-by_q).max(-by_p), by_q.max(by_p))","(if crate::mt(54) { -leaves } else { leaves }).select_le_zero((-by_q).max(-by_p), by_q.max(by_p))"),
(55,A,"if self.passes(&p, &q, band) || self.passes(&q, &p, band) {","if self.passes(&p, &q, band) || !crate::mt(55) && self.passes(&q, &p, band) {"),
(56,A,"*pairs += HALVED - 1;","if !crate::mt(56) { *pairs += HALVED - 1; }"),
(57,A,"if on(p, q) || on(q, p) {" if False else "&& (on(p, q) || on(q, p)) {","&& (on(p, q) || !crate::mt(57) && on(q, p)) {"),
(58,A,"if self.far_apart(p, q, band) {","if !crate::mt(58) && self.far_apart(p, q, band) {"),
(59,A,"by_q.max(by_p))","if crate::mt(59) { by_q } else { by_q.max(by_p) })"),
(30,V,"let segment = |d: T| segment_curvature(fit / (T::one() + d), third);","let segment = |d: T| segment_curvature(fit / (T::one() + if crate::mt(30) { d.abs() } else { d }), third);"),
(60,V,"let one_less = |d: T| d.select_le_zero(fit + d.powi(2) - d, fit / (T::one() + d));","let one_less = |d: T| if crate::mt(60) { let below = d.min(T::zero()); fit / (T::one() + d.max(T::zero())) + below.powi(2) - below } else { d.select_le_zero(fit + d.powi(2) - d, fit / (T::one() + d)) };"),
]
src={}
for n,f,a,b in ms:
    t=src.setdefault(f,open(f).read()); assert t.count(a)==1,(n,t.count(a)); src[f]=t.replace(a,b)
for f,t in src.items(): open(f,'w').write(t)
l=B+'lib.rs'; t=open(l).read()
t+="\n#[doc(hidden)]\n#[allow(warnings, clippy::all)]\npub fn mt(n: u32) -> bool {\n    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();\n    *M.get_or_init(|| std::env::var(\"MUT\").ok().and_then(|x| x.parse().ok()).unwrap_or(0)) == n\n}\n"
open(l,'w').write(t)
c='crates/geom-brep/Cargo.toml'; t=open(c).read(); open(c,'w').write(t+'\n[[test]]\nname = "k6sph"\npath = "tests/k6sph.rs"\n')
open('crates/geom-brep/tests/k6sph.rs','w').write('#![allow(warnings, clippy::all)]\nmod shared;\nmod a_spheroid_face_measures_its_closed_form;\nmod a_spheroid_face_with_an_edge_aslant;\n')
