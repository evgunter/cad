import sys, pathlib
R = "/tmp/claude-0/s/186654936786/scratchpad/c-tree/crates/topo/src/"
M = {
 "E2-the-lowering-checks-only-where-the-first-operand-moves": ("boolean/ops.rs",
   "                    used_on_every_moved_face(&glue, (a, b), (pair.a, pair.b), &census);\n",
   "                    if census.kept == Operand::B {\n                        used_on_every_moved_face(&glue, (a, b), (pair.a, pair.b), &census);\n                    }\n"),
 "E4-a-given-glues-failed-check-answers-not-glued": ("boolean/mod.rs",
   "            Some(verdict) => verdict.used_on(a, b),\n            None => glue.unread_use_on(a, b),\n        };\n        Some(used.unwrap_or_else(|| {",
   "            Some(verdict) => verdict.used_on(a, b),\n            None => return glue.unread_use_on(a, b),\n        };\n        Some(used.unwrap_or_else(|| {"),
 "E10-the-meeting-never-turns-a-b-first-pair": ("boolean/fan.rs",
   "        let (fa, fb) = if a_op == Operand::A {\n            (a.face, b.face)\n        } else {\n            (b.face, a.face)\n        };\n        verdict.on(fa, fb)",
   "        let (fa, fb) = (a.face, b.face);\n        let _ = a_op;\n        verdict.on(fa, fb)"),
 "E13-the-moved-face-check-passes-every-given-glue": ("boolean/ops.rs",
   "            None => glue.unread_use_on(x, y),\n        };\n        if used.is_none() {",
   "            None => return,\n        };\n        if used.is_none() {"),
}
path, old, new = M[sys.argv[1]]
p = pathlib.Path(R + path); s = p.read_text()
assert s.count(old) == 1, (sys.argv[1], s.count(old))
p.write_text(s.replace(old, new))
