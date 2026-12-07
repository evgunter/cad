REVIEWER DELTA ADDENDUM, PR 8613 @ 97479a895880. Nothing MAJOR. Verdict unchanged: APPROVE-WITH-FIXES.

**1. F22, the K-stream row — closed, one remainder (MINOR, BY-INSPECTION, sure).**
- Ran `route_rows::a_body_that_meshes_records_its_pinned_k_stream_and_bytes` at default ε, 1e-6 and 1e-12 with output shown: green at all three; exactly one stand-down, at 1e-6, on "ball less a slab at 0.3 turned 3e-1"; none at the other two ε.
- The other eight can go red: each body's run digest, hit digest and bytes are compared to the table and every moved row is listed; a body missing from the table also fails.
- Remainder: `k_slab`'s guard pins the refusal's class (`Escalated`, `SectorSide`, `curve_face_departure`) but not the body or the ε. All three slab poses go through it, so the same refusal on either small-turn pose, or at the default ε, would stand down green. The lemon helper next door does pin ε (`tol.eps() <= 1e-12`); this one does not.

**2. F11 and F12 by run.**
- F11 closed. `a_revolved_band_meshes_with_its_meridian_points_between_rows` green; I printed the participation count (test file edited, then restored): whole turn 1, quarter turn 2, two radians 2 off-row meridian points, at both δ, with 3 rows and 2 meridian chords. So the assert is not vacuous and has room to fail. I built no code mutant for it: nothing cheap puts a meridian chord point on a row.
- F11's fillet row (`…slit_points_on_its_row`) green.
- F12: `the_one_face_ball`'s five rows green at three ε. Status as before: the retired property is stated as unread, not pinned.

**3. Nearest-copy half of F2 — not re-run on this head.** The sweep test build is over 15 minutes here. Standing evidence, from the frozen head 7033107680 where `on_their_rows` is the same code: with the nearest-copy rule off, `the_football_revolves::the_wide_apples_and_the_lower_needle_mesh_and_measure` and `the_football_revolves::a_horns_cusp_revolved_part_way_is_its_lune` went red (2 of 43 sweep/step-import rows), and in my probe 288 partial-horn meshes refused `SelfTouchingTrimLoop` or `TrimLoopOrientation`.

**4. One claim each, F15–F18.**
- F15: the body's mesh and sweep tables against the committed compare files: match (in the delta report).
- F16: false for wedges at δ 3 (MINOR 1 of the delta report); stands.
- F17, per-body time ratios: re-read from my own probe runs (best of two a side, single thread, whole `tessellate` wall time, so planes included). Head over base at δ 1e-2 / 1e-3 / 1e-4: cylinder 0.50 / 0.57 / 0.62; frustum 0.67 / 0.70 / 0.85; ball 1.15 / 1.11 / 1.50; torus 1.50 / 1.45 / 1.60; lemon 1.60 / 1.73 / 1.72. Same direction as the body's table on all five; my torus is higher than its 1.38 / 1.13, my lemon about the same. My quarter-ball wedge reads 0.44–0.77 against the body's "ball wedge 1.33 / 1.59", but mine is sub-10 ms and cap-dominated, so I do not set it against the body's figure. The filed row `the-chart-lane-costs-a-doubly-curved-face-more-than-the-retired-lane.md` exists.
- F18, the strutted cap: the compare file has it as the body says: `Curved` on base, refusing `Triangulation` at δ and δ/2 and meshing 22 at 2δ, now `DomainUnread:OuterOpen` at all three. Holds.

**5. By read.**
- F13: the gate's subject text says "chart lane"; closed.
- F20: mesh's own prose is clean of "trimmed lane". One left outside: `crates/sweep/src/test_support.rs:224` ("`mesh`'s trimmed-lane and join rows"). The other sweep hits are props' quadrature lane, rightly kept. NOTE, sure.
- F21: the K-stream row is out of the slow filter and runs 0.08–0.10 s here; right. The frustum note is re-timed. The three sweep rows are in the filter with both timings in the comment; I did not re-time them. NOTE, unsure: the two `the_one_slit_band` rows stay in the slow filter under a 0.22 s note and ran 0.03 s and 0.10–0.11 s here.

Ran: three test filters at three ε; one participation print. Read: `route_rows.rs` (the K corpus and row), `the_one_slit_band.rs`, the nextest diff, the compare file's cap rows. Checkout is clean; nothing committed or pushed.
