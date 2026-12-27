"""Puts every mutant behind a switch (the environment's MUT=n), so that one build runs them all.
python3 review/mutants.py ; git checkout crates/geom-brep/src  puts it back."""
B='crates/geom-brep/src/'
C=B+'props/curved/spheroid/carried.rs'; A=B+'props/curved/spheroid/aslant.rs'; S=B+'props/curved/spheroid.rs'; R=B+'props/quad/spheroid_rim.rs'; V=B+'props/curved.rs'
ms=[
(1,C,"stray: outside.abs() + image.off_the_circle(&frame, height, radius),","stray: (if crate::mt(1) { T::zero() } else { outside.abs() }) + image.off_the_circle(&frame, height, radius),"),
(2,C,"stray: image.off_the_circle(&frame, height, great.radius),","stray: if crate::mt(2) { T::zero() } else { image.off_the_circle(&frame, height, great.radius) },"),
(3,C,"(frame.axis() * height - self.c).norm() + ends.sqrt()","(if crate::mt(3) { T::zero() } else { (frame.axis() * height - self.c).norm() }) + ends.sqrt()"),
(4,C,"let ends = x.norm_squared().max(y.norm_squared()) + x.dot(y).abs();","let ends = x.norm_squared().max(y.norm_squared()) + if crate::mt(4) { T::zero() } else { x.dot(y).abs() };"),
(5,C,"stray * (radius + T::from_f64(8.0) * steep * stray) * turn","stray * (radius + T::from_f64(if crate::mt(5) { 0.0 } else { 8.0 }) * steep * stray) * turn"),
(6,C,"let share = (self.ratio() - T::one()).abs() / self.ratio().max(T::one());","let share = if crate::mt(6) { T::zero() } else { (self.ratio() - T::one()).abs() / self.ratio().max(T::one()) };"),
(7,C,"area: (self.ratio().max(T::one()) * strips).left_out(),","area: (if crate::mt(7) { strips } else { self.ratio().max(T::one()) * strips }).left_out(),"),
(8,C,"flux: (two * self.ratio() * a * strips).left_out(),","flux: (if crate::mt(8) { self.ratio() * a * strips } else { two * self.ratio() * a * strips }).left_out(),"),
(9,S,"sum: joins.sum + read + (rate * long).left_out(),","sum: joins.sum + read + (if crate::mt(9) { T::zero() } else { (rate * long).left_out() }),"),
(10,S,"let aside = T::tau() * self.on.joins(&region).length;","let aside = if crate::mt(10) { T::one() } else { T::tau() } * self.on.joins(&region).length;"),
(11,S,"let aside = T::tau()","let aside = if crate::mt(11) { T::zero() } else { T::one() } * T::tau()") ,
(12,A,"return (lower, farthest);","return (lower, if crate::mt(12) { lower } else { farthest });"),
(13,A,"let near_enough = farthest <= (1.03125 * lower).max(floor);","let near_enough = farthest <= (1.03125 * lower).max(floor) || crate::mt(13);"),
(14,R,"let (g, left) = side.kernel(ratio, whole, height.jet(trig));","let side = if crate::mt(14) { Side::of(height.jet(trig).0[0]) } else { side };\n        let (g, left) = side.kernel(ratio, whole, height.jet(trig));"),
(15,R,"let rest = rest + pt(left) * (ri - le) * Interval::from_bounds(-1.0, 1.0);","let rest = rest + pt(if crate::mt(15) { 0.0 } else { left }) * (ri - le) * Interval::from_bounds(-1.0, 1.0);"),
(16,S,"SphereMetre(Some(self.ratio().min(T::one())))","SphereMetre(if crate::mt(16) { None } else { Some(self.ratio().min(T::one())) })"),
(17,S,"sin.select_le_zero(-north(-sin), north(sin))","if crate::mt(17) { sin.select_le_zero(-T::one(), T::one()) * north(sin.abs()) } else { sin.select_le_zero(-north(-sin), north(sin)) }"),
(18,S,"iso: self.placed(e, &iso)?,","iso: self.placed(e, if crate::mt(18) { &read } else { &iso })?,"),
(19,R,"let rest = rest + pt(left)","let rest = (if crate::mt(19) { pt(0.0) } else { rest }) + pt(left)"),
(20,A,"let sum = sum + image.joins(&region).sum;","let sum = if crate::mt(20) { sum } else { sum + image.joins(&region).sum };"),
(21,C,"let less = outside / reach;","let less = if crate::mt(21) { T::zero() } else { outside / reach };"),
(22,A,"let sum = sum + largest * ends * Interval::from_bounds(-1.0, 1.0);","let sum = if crate::mt(22) { sum } else { sum + largest * ends * Interval::from_bounds(-1.0, 1.0) };"),
]
import sys
src={}
for n,f,a,b in ms:
    t=src.setdefault(f,open(f).read())
    if n==11: # over what 10 left
        a="let aside = if crate::mt(10) { T::one() } else { T::tau() } *"; b="let aside = if crate::mt(11) { T::zero() } else if crate::mt(10) { T::one() } else { T::tau() } *"
    if n==19: a="let rest = rest + pt(if crate::mt(15)"; b="let rest = (if crate::mt(19) { pt(0.0) } else { rest }) + pt(if crate::mt(15)"
    assert t.count(a)==1,(n,t.count(a)); src[f]=t.replace(a,b)
for f,t in src.items(): open(f,'w').write(t)
l=B+'lib.rs'; t=open(l).read()
t+="\n#[doc(hidden)]\n#[allow(warnings, clippy::all)]\npub fn mt(n: u32) -> bool {\n    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();\n    *M.get_or_init(|| std::env::var(\"MUT\").ok().and_then(|x| x.parse().ok()).unwrap_or(0)) == n\n}\n"
open(l,'w').write(t)
