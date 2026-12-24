---
id: main-red-the-polygon-close-roster-finds-a-site-in-persist-check
kind: issue
title: main red: fix_loop_polygon_expr finds the polygon close expanded in persist/check.rs
status: open
opened: 2026-12-10
priority: P2
cost: C
---


(Filed by SYM's valuation lane, 2026-12-10.) The slow row
`fix_loop_polygon_expr::the_polygon_close_is_written_once_in_shipped_src`
(`crates/editor-core/tests/fix_loop_polygon_expr.rs`, its roster
assertion near line 149) is red at the default ε on probe run 48616203179
(`sym/valuation`, which touches no `crates/editor-core/src`, so the
sources it scans are main's at `7f164d8698`):

    left: ["crates/editor-core/src/persist/check.rs", "crates/editor-core/src/program.rs"]
    right: ["crates/editor-core/src/program.rs"]

The needle matches a site in `crates/editor-core/src/persist/check.rs`
(the load door's tests build a polygon through
`LoopProgram::polygon`, `persist::check` near line 3075; whether the hit
is that test module or a shipped site is the first thing to read).
Either route the site through `LoopProgram::polygon_expr` or give the
roster its line with a reason. Not bisected.
