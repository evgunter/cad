import subprocess, os, sys
wt = os.path.expanduser("~/.local/share/cad-work/r7876/wt")
f = os.path.join(wt, "crates/topo/src/boolean/carrier_touch.rs")
orig = open(f).read()
M = {
 "M1-no-curvature": [("+ self.curl * (r.powi(2) + escalate * r);", ";")],
 "M2-no-turn-check": [("T::from_f64(0.25) - reach * curl", "T::from_f64(1e9) - reach * curl")],
 "M3-no-inwalk-ball": [("            Ok(off) => Ok(off),\n            Err(e) if e.refusal().is_ok() => Ok(false),", "            Ok(off) => Ok(off && false),\n            Err(e) if e.refusal().is_ok() => Ok(false),")],
 "M4-flip-conormal": [("(Some(FaceContainment::In), Some(FaceContainment::Out)) => across,", "(Some(FaceContainment::In), Some(FaceContainment::Out)) => across * -T::one(),"), ("(Some(FaceContainment::Out), Some(FaceContainment::In)) => across * -T::one(),", "(Some(FaceContainment::Out), Some(FaceContainment::In)) => across,")],
 "M5-no-end-chord": [("if (at_exit(0) || at_exit(1)) && chord_zero {", "if false && (at_exit(0) || at_exit(1)) && chord_zero {")],
 "M6-no-holds-in-clears": [("        self.holds(m, ell)\n            && matches!(", "        true\n            && matches!(")],
 "M7-no-slack": [("            + self.slack\n", "")],
 "M8-no-past-floor": [("|| (by_exit && !chord_zero)", "|| false")],
 "M9-curv-half-escalate-term-dropped": [("(r.powi(2) + escalate * r)", "(r.powi(2))")],
}
env = dict(os.environ, CARGO_TARGET_DIR=os.path.expanduser("~/.local/share/cad-work/r7876/target"))
for name, subs in M.items():
    s = orig
    for a, b in subs:
        assert s.count(a) == 1, (name, a)
        s = s.replace(a, b)
    open(f, "w").write(s)
    for eps in ["", "1e-6", "1e-12"]:
        e = dict(env)
        if eps: e["CAD_TOLERANCE_EPS"] = eps
        r = subprocess.run(["cargo", "nextest", "run", "-p", "topo", "--lib", "-E", "test(/carrier_touch_rows::a_spline_leaving/)"], cwd=wt, env=e, capture_output=True, text=True)
        out = r.stdout + r.stderr
        msg = [l for l in out.splitlines() if "off the face is" in l][:1]
        print(name, eps or "default", "RED" if r.returncode else "green", msg, flush=True)
open(f, "w").write(orig)
print("done", flush=True)
