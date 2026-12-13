#!/usr/bin/env python3
"""Mutant sweep over polynomial.rs against polynomial_rows (review 9150-r2)."""
import subprocess, sys, pathlib
F = pathlib.Path("/home/user/cad/crates/geom/src/curves/conic/polynomial.rs")
M = [
 ("jet-third-leibniz", "f[0] * g[3] + three(f[1] * g[2]) + three(f[2] * g[1])", "f[0] * g[3] + (f[1] * g[2]) + three(f[2] * g[1])"),
 ("jet-kappa2-sign", "([k0, -s, -c, s], [s0, c, -s, -c])", "([k0, -s, c, s], [s0, c, -s, -c])"),
 ("jet-sincos-uncharged", "let (s, c) = running_sin_cos(theta);", "let (s, c) = { let (s, c) = theta.sin_cos(); (exact(s), exact(c)) };"),
 ("range-no-fourth", "+ self.fourth_over((t0, t1)) * w.powi(4) / T::from_f64(24.0);", ";"),
 ("range-second-halved", "+ j[2].magnitude() * w.powi(2) * half", "+ j[2].magnitude() * w.powi(2) * half * half"),
 ("range-value-unwidened", "(j[0].lower_end() - spread, j[0].upper_end() + spread)", "(j[0].value - spread, j[0].value + spread)"),
 ("half-angle-t2-offset", "let kt = poly([k0, T::zero() - two * sa, T::zero() - (ca + kc)]);", "let kt = poly([k0, T::zero() - two * sa, T::zero() - ca]);"),
 ("half-angle-t1", "let st = poly([s0, two * ca, T::zero() - (sa + ks)]);", "let st = poly([s0, ca, T::zero() - (sa + ks)]);"),
 ("half-angle-rebased-constant", "let (k0, s0) = kappa_sigma(self.held, anchor);", "let (k0, s0) = { let (s, c) = anchor.sin_cos(); (c - kc, s - ks) };"),
 ("sq-cross-undoubled", "put(1, 1, dot(up, vp).doubled(), two * am * bm);", "put(1, 1, dot(up, vp), two * am * bm);"),
 ("dover-no-halfwidth", "let sups = ((k.abs() + w).min(turn_k), (s.abs() + w).min(turn_s));", "let sups = (k.abs().min(turn_k), s.abs().min(turn_s));"),
 ("dover-rates-unwidened", "let (rs, rc) = (cap(sin.abs() + w), cap(cos.abs() + w));", "let (rs, rc) = (cap(sin.abs()), cap(cos.abs()));"),
 ("noise-no-eval", "errors + rounding_charge(values)", "errors"),
 ("split-mean", "let wider = ks.powi(2).max(ss.powi(2));", "let wider = (ks.powi(2) + ss.powi(2)) * half;"),
 ("split-no-shift", "first.c[1][0] = c(1, 0) - shift(k_c);", "first.c[1][0] = c(1, 0);"),
 ("height-skew-uncharged", "c.c[1][0] = off(p, rp).with_charge(a.abs() * skew.0);", "c.c[1][0] = off(p, rp);"),
 ("height-off-dropped", "exact(plain).with_charge(run.error + (plain - run.value).abs())", "exact(plain).with_charge(run.error)"),
 ("turn-sups-centre", "Held::Arc { phase: (c0, s0) } => (T::one() + c0.abs(), T::one() + s0.abs()),", "Held::Arc { phase: (c0, s0) } => (T::one(), T::one()),"),
 ("dbound-no-slack", ".fold(base + top * slack, |acc, (k, &a)| {", ".fold(base, |acc, (k, &a)| {"),
 ("extremes-rounded-no-coeff", "let error = h.error\n            + p.error * ks\n            + q.error * ss\n            +", "let error = "),
]
orig = F.read_text()
sel = sys.argv[1:] 
for name, a, b in M:
    if sel and name not in sel: continue
    if orig.count(a) != 1:
        print(f"{name}: PATTERN COUNT {orig.count(a)}", flush=True); continue
    F.write_text(orig.replace(a, b))
    try:
        r = subprocess.run(["cargo", "test", "-p", "geom", "--lib", "polynomial_rows", "--", "--test-threads", "4"],
                           cwd="/home/user/cad", capture_output=True, text=True, timeout=900)
        out = r.stdout + r.stderr
        if "error[E" in out or "could not compile" in out:
            verdict = "UNBUILT"
        elif "test result: ok" in out:
            verdict = "SURVIVED"
        else:
            failed = [l.split()[1] for l in out.splitlines() if l.startswith("test ") and l.endswith("FAILED")]
            verdict = "KILLED by " + ",".join(x.split("::")[-1] for x in failed)
    finally:
        F.write_text(orig)
    print(f"{name}: {verdict}", flush=True)
