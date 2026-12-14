import subprocess, sys, os
WT='/home/user/cad'
NR='crates/geom/src/curves/conic/polynomial/norm.rs'; PL='crates/geom/src/curves/conic/polynomial.rs'
M=[
 ('N01 refine never halves', NR, 'const MOST_HALVINGS: usize = 192;', 'const MOST_HALVINGS: usize = 0;'),
 ('N02 locate takes no Newton step', NR, 'const NEWTON_STEPS: usize = 4;', 'const NEWTON_STEPS: usize = 0;'),
 ('N03 pieces: one piece', NR, 'n.clamp(1, MOST_PIECES)', 'n.clamp(1, 1)'),
 ('N04 least_piece reads the uncharged end', NR, 'let bound = (lo.lower_end() / length', 'let bound = (lo.value / length'),
 ('N05 least_piece reads the upper end (unsound)', NR, 'let bound = (lo.lower_end() / length', 'let bound = (lo.upper_end() / length'),
 ('N06 most_piece drops the across term (unsound)', NR, 'let whole = (along.powi(2) + across).sqrt();', 'let whole = along;'),
 ('N07 most drops the turn bound', NR, '        pieces.min(turn)\n', '        pieces\n'),
 ('N08 segment: end regimes dropped where it meets (unsound)', NR, '(lo.lo() < s0.hi()).then(|| self.ends[0].least_piece(span)),\n            (hi.hi() > s1.lo()).then(|| self.ends[1].least_piece(span)),', '(!meets && lo.lo() < s0.hi()).then(|| self.ends[0].least_piece(span)),\n            (!meets && hi.hi() > s1.lo()).then(|| self.ends[1].least_piece(span)),'),
 ('N09 segment: beside read everywhere (loose)', NR, 'meets.then(|| self.beside.least_piece(span)),', 'true.then(|| self.beside.least_piece(span)),'),
 ('N10 shifted height drops the shift', NR, '.plus(exact(T::zero() - s) * dot)', '.plus(exact(T::zero()) * dot)'),
 ('N11 most_piece near without the across correction (unsound)', NR, 'let near = phi.upper_end() + across / (floor + floor).max(T::from_f64(f64::MIN_POSITIVE));', 'let near = phi.upper_end();'),
 ('N12 refine stop: rounding x1e6', NR, 'reading.point.hi() - reading.bound.lo() <= reading.rounding.hi()', 'reading.point.hi() - reading.bound.lo() <= 1.0e6 * reading.rounding.hi()'),
 ('N13 extent_rounded: narrow window always reads ends (unsound)', PL, 'let hi = (T::zero() - s0).max(s1).select_le_zero(crest, ends.1);\n        let lo = s0.max(T::zero() - s1).select_le_zero(trough, ends.0);', 'let hi = ends.1;\n        let lo = ends.0;'),
 ('N14 extent_rounded: crest test inverted', PL, 'let hi = (T::zero() - s0).max(s1).select_le_zero(crest, ends.1);', 'let hi = (T::zero() - s0).max(s1).select_le_zero(ends.1, crest);'),
 ('N15 extent_rounded: no error charged', PL, '        (charged(lo, error), charged(hi, error))\n    }\n\n    /// The first-order bound', '        (charged(lo, T::zero()), charged(hi, T::zero()))\n    }\n\n    /// The first-order bound'),
 ('N16 segment point: reads beside regime only for its value', NR, 'point: a.point.min(b.point),', 'point: a.point,'),
 ('N17 refine enough ignored', NR, 'let beaten = enough.is_some_and(|e| reading.bound.hi() <= e.lo());', 'let beaten = false;'),
 ('N18 direction: first row always', NR, 'r.select_le_zero(first, v[i].value / safe)', 'first'),
]
only=sys.argv[1:]
for name,f,a,b in M:
    if only and not any(name.startswith(o) for o in only): continue
    p=os.path.join(WT,f); s=open(p).read()
    if s.count(a)!=1: print(name,'PATTERN COUNT',s.count(a),flush=True); continue
    open(p,'w').write(s.replace(a,b))
    try:
        r=subprocess.run(['nice','cargo','nextest','run','-p','geom','-p','sweep','--lib','--no-fail-fast','-E','(test(/polynomial|norm|conic/) & package(geom)) | (package(sweep) & not test(review_))'],cwd=WT,capture_output=True,text=True)
    finally:
        open(p,'w').write(s)
    out=r.stdout+r.stderr
    fails=sorted(set(l.split()[-1] for l in out.splitlines() if l.strip().startswith('FAIL')))
    comp='could not compile' in out
    print(name,'=>','COMPILE-ERROR' if comp else ('RED' if fails else 'SURVIVED'),len(fails),flush=True)
    for x in fails[:8]: print('    ',x,flush=True)
