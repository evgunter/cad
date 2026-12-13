import subprocess, sys, os
WT=os.path.expanduser('~/.local/share/cad-work/review-9165/wt')
EF='crates/sweep/src/blend/open/end_face.rs'; SG='crates/sweep/src/blend/surgery.rs'
M=[
 ('M01 scaled_over drops y', EF, 'conic_range(&x.square().sum(&y.square()), window)', 'conic_range(&x.square(), window)'),
 ('M02 scaled_over y over a not b', EF, 'section.v_ref() * (T::one() / b)', 'section.v_ref() * (T::one() / a)'),
 ('M03 scaled_over ignores window (whole turn)', EF, 'conic_range(&x.square().sum(&y.square()), window)', 'conic_range(&x.square().sum(&y.square()), (T::zero(), T::from_f64(6.283185307179586)))'),
 ('M04 scaled_over swaps lo/hi roots', EF, '        (root(lo), root(hi))\n    }\n\n    /// **How far inside the section', '        (root(hi), root(lo))\n    }\n\n    /// **How far inside the section'),
 ('M05 straddle never halves', EF, 'if meets && (before || past) && depth < STRADDLE_DEPTH {', 'if false && meets && (before || past) && depth < STRADDLE_DEPTH {'),
 ('M06 straddle depth 1', EF, 'const STRADDLE_DEPTH: u32 = 40;', 'const STRADDLE_DEPTH: u32 = 1;'),
 ('M07 before reads far end', EF, 'take(root(conic_range(&self.ends[0], (t0, t1)).0));', 'take(root(conic_range(&self.ends[1], (t0, t1)).0));'),
 ('M08 past arm dropped', EF, '        if past {\n            take(root(conic_range(&self.ends[1], (t0, t1)).0));\n        }', '        if past && !meets {\n            take(root(conic_range(&self.ends[1], (t0, t1)).0));\n        }'),
 ('M09 before arm dropped when meets', EF, '        if before {\n            take(root(conic_range(&self.ends[0], (t0, t1)).0));\n        }', '        if before && !meets {\n            take(root(conic_range(&self.ends[0], (t0, t1)).0));\n        }'),
 ('M10 end arm reads greatest not least', EF, 'take(root(conic_range(&self.ends[0], (t0, t1)).0));', 'take(root(conic_range(&self.ends[0], (t0, t1)).1));'),
 ('M11 across without max(0) -> abs unsound: takes -right only', EF, 'take(left.max(T::zero() - right).max(T::zero()));', 'take((T::zero() - right).max(T::zero()));'),
 ('M12 across read when not meets instead of ends', EF, '        if meets {\n            let (left, right)', '        if true {\n            let (left, right)'),
 ('M13 least takes max not min across pieces (off_segment)', EF, '.map(|piece| reads.least(piece, 0))\n        .reduce(|m, x| m.min(x))', '.map(|piece| reads.least(piece, 0))\n        .reduce(|m, x| m.max(x))'),
 ('M14 conic_least no halving', SG, 'const MOST_HALVINGS: usize = 96;', 'const MOST_HALVINGS: usize = 0;'),
 ('M15 conic_least gap 1e-3', SG, 'const LEAST_GAP: f64 = 1.0e-9;', 'const LEAST_GAP: f64 = 1.0e-3;'),
 ('M16 conic_least stop without noise', SG, 'if point - bound.lo() <= noise + LEAST_GAP * point.abs() {', 'if point - bound.lo() <= LEAST_GAP * point.abs() {'),
 ('M17 piece_least middle only', SG, 'middle.0.max(start.0).max(end.0),', 'middle.0,'),
 ('M18 piece_least ends only', SG, 'middle.0.max(start.0).max(end.0),', 'start.0.max(end.0),'),
 ('M19 piece_least third not charged (unsound)', SG, 'let k = k_lo - third * back.max(ahead);', 'let k = k_lo;'),
 ('M20 piece_least v_hi for v_lo (unsound)', SG, 'let bound =\n            v_lo + ', 'let bound =\n            v_hi + '),
 ('M21 quadratic_least ignores vertex (unsound)', SG, 'k.select_le_zero(end, vertex.min(end))', 'end'),
 ('M22 conic_range hi = -least(f,false)', SG, 'T::zero() - conic_least(f, window, true),', 'conic_least(f, window, false),'),
 ('M23 conic_pieces single piece', SG, 'let n = (width / PIECE_TURN).ceil().clamp(1.0, MOST_PIECES);', 'let n = (width / PIECE_TURN).ceil().clamp(1.0, 1.0);'),
 ('M24 piece_least back slope uses s_lo (unsound)', SG, 'quadratic_least(T::zero() - s_hi, k, back)', 'quadratic_least(s_lo, k, back)'),
 ('M25 piece_distance ellipse arm = base (old centre reading)', SG, '            let squared = e.position().squared_distance(c, None);\n            let (lo, hi) = conic_range(&squared, (ta, tb));\n            Some((root(lo), root(hi)))', '            let (d, major) = ((e.frame().origin() - c).norm(), geom::Conic::speed_hi(e));\n            Some(((d - major).max(T::zero()), d + major))'),
 ('M26 conic_least returns point value not bound (unsound)', SG, '        .map(|(_, (bound, _))| bound)\n        .reduce(|a, b| a.min(b))', '        .map(|(_, (_, point))| point)\n        .reduce(|a, b| a.min(b))'),
 ('M27 flip sign not applied to curve bound', SG, 'let k = k_lo - third * back.max(ahead);', 'let k = k_lo + third * back.max(ahead);'),
]
only = sys.argv[1:] 
extra = os.environ.get('MUT_FILTER', '')
for name, f, a, b in M:
    if only and not any(name.startswith(o) for o in only): continue
    p=os.path.join(WT,f); s=open(p).read()
    if s.count(a)!=1:
        print(name, 'PATTERN COUNT', s.count(a), flush=True); continue
    open(p,'w').write(s.replace(a,b))
    cmd=['nice','cargo','nextest','run','-p','sweep','--lib','--no-fail-fast']+(['-E',extra] if extra else [])
    r=subprocess.run(cmd,cwd=WT,capture_output=True,text=True)
    out=r.stdout+r.stderr
    fails=sorted(set(l.split('sweep ')[-1].strip() for l in out.splitlines() if l.strip().startswith('FAIL') or 'TIMEOUT' in l[:20]))
    comp = 'error: could not compile' in out
    summ=[l for l in out.splitlines() if 'Summary' in l]
    print(name, '=>', 'COMPILE-ERROR' if comp else ('KILLED' if r.returncode!=0 else 'SURVIVED'), summ[-1].strip() if summ else '', flush=True)
    for x in fails: print('    ', x, flush=True)
    open(p,'w').write(s)
