"""Mutants of PR 10553: python3 mutants_10553.py <worktree at db4468a79> <target dir>.
Each runs profile's lib and integration tests; a survivor fails none."""
import subprocess, os, re, sys
W, TARGET = sys.argv[1:3]
P = 'crates/profile/src/'
E, L, H, T, X = (P + f for f in ('path/ellipse.rs', 'lift.rs', 'path/shape.rs', 'structure.rs', 'path/prefix.rs'))
M = [
 ('semi-axes swapped', E, 'semi_u: a,\n            semi_v: b,', 'semi_u: b,\n            semi_v: a,'),
 ('longer axis always along', E, 'let vertex = centre + principal.get() * a;', 'let vertex = centre + principal.get() * a.max(b);'),
 ('vertex at the other end', E, 'let vertex = centre + principal.get() * a;', 'let vertex = centre - principal.get() * a;'),
 ('clockwise', E, 'sweep: T::tau(),', 'sweep: -T::tau(),'),
 ('direction unnormalized', E, 'super::unit_from_components(along.x, along.y, tol)?', 'geom_core::UnitVec2::normalized(Vec2::new(along.x, along.x))'),
 ('semi-axis gate dropped', E, '[("along", a), ("across", b)]', '[("along", a)]'),
 ('semi-axis names swapped', E, '[("along", a), ("across", b)]', '[("across", a), ("along", b)]'),
 ('near-circle gate skipped', E, 'let Drawn::Ellipse(built) = stored(built, band)? else {', 'let _ = stored::<T>;\n    let Drawn::Ellipse(built) = Drawn::Ellipse(built) else {'),
 ('read-back skipped', E, '''    super::arc_reads_back(
        super::Curved::Ellipse(built),
        vertex,
        vertex,
        band,
        piece,
        form.verb(),
    )?;''', '    let _ = piece;'),
 ('lift tries two frames', L, 'for _ in 0..4 {', 'for _ in 0..2 {'),
 ('lift keeps semi-axes on a quarter turn', L, 'semi_u: ellipse.semi_v,\n            semi_v: ellipse.semi_u,', 'semi_u: ellipse.semi_u,\n            semi_v: ellipse.semi_v,'),
 ('walk takes it for an arc', H, 'carrier_pieces(Verb::Ellipse, 0), Seg::Ellipse)', 'carrier_pieces(Verb::Ellipse, 0), Seg::Arc)'),
 ('walk takes it for a line', H, 'carrier_pieces(Verb::Ellipse, 0), Seg::Ellipse)', 'carrier_pieces(Verb::Ellipse, 0), Seg::Straight)'),
 ('no pieces', T, 'crate::Verb::Ellipse => ELLIPSE_PIECES,', 'crate::Verb::Ellipse => 0,'),
 ('no anchor', X, '            | Step::Ellipse { centre, .. }\n            | Step::Rectangle { centre, .. },', '            | Step::Rectangle { centre, .. },'),
]
env = dict(os.environ, CARGO_TARGET_DIR=TARGET, CARGO_INCREMENTAL='1')
for name, f, a, b in M:
    path = W + '/' + f
    whole = open(path).read()
    if whole.count(a) != 1:
        print(name, '!! matches', whole.count(a), flush=True)
        continue
    open(path, 'w').write(whole.replace(a, b))
    try:
        r = subprocess.run([W + '/local-scripts/with-build-slot.sh', '--', 'cargo', 'test', '-p', 'profile', '--test', 'all', '--lib', '--no-fail-fast'],
                           cwd=W, env=env, capture_output=True, text=True)
    finally:
        open(path, 'w').write(whole)
    fails = re.findall(r'^test (\S+) \.\.\. FAILED', r.stdout, re.M)
    if 'could not compile' in r.stderr:
        print(name, '| BUILD FAILS', r.stderr[-500:], flush=True)
    else:
        print(name, '| failed', len(fails), fails[:6], re.findall(r'test result: \S+ (\d{2,}) passed', r.stdout), flush=True)
