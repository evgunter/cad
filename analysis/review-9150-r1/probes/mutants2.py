#!/usr/bin/env python3
"""Review 9150 r1 (second pass: the survivors of mutants.py against -p geom -p geom-brep): a hand mutant sweep over geom's conic/polynomial.rs, run against polynomial_rows.
Usage: mutants.py TREE OUT"""
import subprocess, sys, os
tree, out = sys.argv[1], sys.argv[2]
path = tree + '/crates/geom/src/curves/conic/polynomial.rs'
orig = open(path).read()
M = [
 ("jet_mul-2nd-cross-undoubled", "f[0] * g[2] + (f[1] * g[1]).doubled() + f[2] * g[0]", "f[0] * g[2] + (f[1] * g[1]) + f[2] * g[0]"),
 ("jet_mul-3rd-binomial", "f[0] * g[3] + three(f[1] * g[2]) + three(f[2] * g[1]) + f[3] * g[0]", "f[0] * g[3] + (f[1] * g[2]) + three(f[2] * g[1]) + f[3] * g[0]"),
 ("kappa-jet-3rd-sign", "([k0, -s, -c, s], [s0, c, -s, -c])", "([k0, -s, -c, -s], [s0, c, -s, -c])"),
 ("sigma-jet-2nd-sign", "([k0, -s, -c, s], [s0, c, -s, -c])", "([k0, -s, -c, s], [s0, c, s, -c])"),
 ("jet-coefficient-bound-dropped", "*fk = *fk + self.c[i][j] * mk;", "*fk = *fk + exact(self.c[i][j].value) * mk;"),
 ("jet-arc-read-as-centre", "Held::Arc { phase } => running_offsets(theta, phase),", "Held::Arc { phase } => { let _ = phase; (c, s) }"),
 ("range-fourth-tail-dropped", "+ self.fourth_over((t0, t1)) * w.powi(4) / T::from_f64(24.0);", ";"),
 ("range-first-term-halved", "let spread = j[1].magnitude() * w", "let spread = j[1].magnitude() * w * half"),
 ("range-second-term-dropped", "+ j[2].magnitude() * w.powi(2) * half", ""),
 ("range-value-bound-dropped", "(j[0].lower_end() - spread, j[0].upper_end() + spread)", "(j[0].value - spread, j[0].value + spread)"),
 ("half-kappa-t2-sign", "let kt = poly([k0, T::zero() - two * sa, T::zero() - (ca + kc)]);", "let kt = poly([k0, T::zero() - two * sa, T::zero() - (ca - kc)]);"),
 ("half-sigma-t1-undoubled", "let st = poly([s0, two * ca, T::zero() - (sa + ks)]);", "let st = poly([s0, ca, T::zero() - (sa + ks)]);"),
 ("half-constant-rebased", "let (k0, s0) = kappa_sigma(self.held, anchor);", "let (k0, s0) = (ca - kc, sa - ks);"),
 ("half-lift-exponent", "pow(lift, d - i - j)", "pow(lift, d - i)"),
 ("half-anchor-ignored", "let (sa, ca) = anchor.sin_cos();", "let (sa, ca) = (anchor * T::zero()).sin_cos();"),
 ("window-sups-without-halfwidth", "let sups = ((k.abs() + w).min(turn_k), (s.abs() + w).min(turn_s));", "let sups = ((k.abs()).min(turn_k), (s.abs()).min(turn_s));"),
 ("window-rates-without-halfwidth", "let (rs, rc) = (cap(sin.abs() + w), cap(cos.abs() + w));", "let (rs, rc) = (cap(sin.abs()), cap(cos.abs()));"),
 ("majorant-sigma-rates-swapped", "let sj = [ss, rate[1], rate[0], rate[1], rate[0]];", "let sj = [ss, rate[0], rate[1], rate[0], rate[1]];"),
 ("majorant-coefficient-bound-dropped", "let c = self.c[i][j].magnitude();", "let c = self.c[i][j].value.abs();"),
 ("fourth-over-reads-third", "self.derivative_over(4, window)", "self.derivative_over(3, window)"),
 ("window-uncapped-by-turn", ".min(self.derivative_bound(order))", ""),
 ("sqdist-cross-term-undoubled", "put(1, 0, dot(e, up).doubled(), two * dm * am);", "put(1, 0, dot(e, up), two * dm * am);"),
 ("sqdist-c11-undoubled", "put(1, 1, dot(up, vp).doubled(), two * am * bm);", "put(1, 1, dot(up, vp), two * am * bm);"),
 ("height-skew-uncharged", "c.c[1][0] = off(p, rp).with_charge(a.abs() * skew.0);", "c.c[1][0] = off(p, rp);"),
 ("height-constant-uncharged", "c.c[0][0] = off(h, rh);", "c.c[0][0] = exact(h);"),
 ("height-pair-uncharged", "c.c[0][1] = off(q, rq).with_charge(b.abs() * skew.1);", "c.c[0][1] = exact(q);"),
 ("split-rest-mean", "let wider = ks.powi(2).max(ss.powi(2));", "let wider = (ks.powi(2) + ss.powi(2)) * half;"),
 ("split-first-shift-undoubled", "let shift = |k: T| (m * exact(k)).doubled();", "let shift = |k: T| (m * exact(k));"),
 ("split-centre-constant-without-m", "Held::Centre => c(0, 0) + m,", "Held::Centre => c(0, 0),"),
 ("noise-coefficient-errors-dropped", "errors + rounding_charge(values)", "rounding_charge(values)"),
 ("noise-evaluation-dropped", "errors + rounding_charge(values)", "errors"),
 ("turn-range-slack-dropped", "(c0 - swing - slack, c0 + swing + slack)", "(c0 - swing, c0 + swing)"),
 ("turn-range-slack-doubled", "(c0 - swing - slack, c0 + swing + slack)", "(c0 - swing - slack - slack, c0 + swing + slack + slack)"),
 ("derivative-bound-order-ignored", "T::integer(u8::try_from(k).unwrap_or(u8::MAX)).powi(order) * a", "a"),
 ("trig-product-diff-sign", "cos[diff] = cos[diff] + cc + ss;", "cos[diff] = cos[diff] + cc - ss;"),
 ("extremes-rounded-uncharged", "let bounded = |value: T| exact(value).with_charge(error);", "let bounded = |value: T| exact(value);"),
 ("product-mag-only", "out.c[i + k][j + l] = out.c[i + k][j + l] + self.c[i][j] * o.c[k][l];", "out.c[i + k][j + l] = out.c[i + k][j + l] + exact(self.c[i][j].value) * exact(o.c[k][l].value);"),
 ("point_at-sum-regrouped", "self.at + (self.u * (a * k) + self.v * (b * s))", "(self.at + self.u * (a * k)) + self.v * (b * s)"),
]
res = open(out, 'w')
ORDER = ['half-constant-rebased', 'noise-evaluation-dropped', 'noise-coefficient-errors-dropped', 'window-sups-without-halfwidth', 'derivative-bound-order-ignored', 'trig-product-diff-sign', 'majorant-coefficient-bound-dropped', 'height-constant-uncharged', 'extremes-rounded-uncharged', 'turn-range-slack-dropped', 'product-mag-only', 'split-centre-constant-without-m', 'range-value-bound-dropped', 'window-rates-without-halfwidth', 'height-pair-uncharged']
M = sorted([m for m in M if m[0] in ORDER], key=lambda m: ORDER.index(m[0]))
for name, old, new in M:
    if orig.count(old) != 1:
        print(name, "PATTERN-COUNT", orig.count(old), file=res, flush=True); continue
    open(path, 'w').write(orig.replace(old, new))
    r = subprocess.run(["cargo", "nextest", "run", "-p", "geom", "-p", "geom-brep", "--profile", "ci", "--no-fail-fast"], cwd=tree, capture_output=True, text=True)
    txt = r.stdout + r.stderr
    if "error: could not compile" in txt or "error[" in txt: verdict = "BUILD-ERROR"
    elif r.returncode == 0: verdict = "SURVIVED"
    else:
        failed = sorted(set(l.split("] ")[-1].strip() for l in txt.splitlines() if l.strip().startswith("FAIL")))
        verdict = "KILLED by %d: " % len(failed) + ", ".join(failed[:4])
    print(name, verdict, file=res, flush=True)
open(path, 'w').write(orig)
print("done", file=res, flush=True)
