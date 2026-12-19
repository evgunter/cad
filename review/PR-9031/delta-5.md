# PR 9031 — delta read 5 (fix pass 4)

Range `164193d64e..47975b89fd` (one commit, seven files), read on the
frozen head `d8d40f9a7d496ba891d6ed7f872fc376b6676944`, detached. PR
thread: 0 comments, 0 review comments. The NIT fixes pushed on top
since are not read.

## Verdict: NOT-MERGEABLE-AS-IS

One MAJOR, on claims 1 and 2 as handed to me: a public mint stores
frames far past the keep and far past the 8u invariant, and nothing
measures them. What fix pass 4 itself changed stands: its three crossing
mints hold at 40M draws each, the pins are honest re-baselines, nothing
newly refuses, and no `f64` bound is left. The MAJOR is not new
arithmetic (the mint is main's, byte for byte); it is that this PR's
invariant, and the charge this PR deletes, both assume it away. My
confidence that it is MAJOR rather than MINOR is `likely`: the exposure
today is one caller, in `editor-core`, which leaves through
`to_affine`.

## Findings

**M1 — MAJOR, DEMONSTRATED, sure on the facts, likely on the rank.
`point_at` mints a frame through `from_aim` with a raw cross and no
keep, up to 5·10⁷ u from a rotation.**
`geom_core::linalg::frame::point_at` (`frame.rs:330`, public; called at
`editor-core/src/placement.rs:208`) forms `perp = roll × aim` and hands
it to `from_aim` (`rigid_motion.rs:2130`), which normalizes it as `u`
and stores `v = cross_of_orthonormal(aim, u)` (`:2144`). The
perpendicular is square to the aim only to the rounding of the cross,
so `u·w` is about `u/width`, `width` the roll's sine off the aim.
Measured, 200,000 draws per width:

| roll off the aim | worst distance to the rotation | frames past 8u |
|---|---|---|
| random pair | 66 u (230 u at 40M draws) | 17 (5,047 of 40M) |
| 1e-1 | 667 u | 1,370 |
| 1e-2 | 2,389 u | 54,108 |
| 1e-4 | 2.6e5 u | 190,959 |
| 1e-6 | 1.5e7 u | 199,768 |
| 1e-8 | 5.4e7 u | 47,163 of the 47,164 not refused |

Every one changes bits under `compose(identity)`. `check_rigid` refuses
the frame's own `to_affine()` as not rigid on 173 of 100,000 at width
1e-1 and 92,433 at 1e-4: the type "that cannot be non-rigid" holds
values its own door rejects. First example at a random pair: target
`[0.503835237031752, 0.6144587828275576, -0.27698345952230397]`, roll
`[0.5497516156178925, 0.6570589888531617, -0.2835385757757942]`, eye at
the origin (Gram 15.9 u). The module doc's "every stored frame is within
8u of the rotation it holds, whatever chain made it" and "the two mints
that cross two axes they already formed" do not count this one; its only
mention (`:426-431`) says the mint is unreachable from outside `linalg`,
which is true of `from_aim` and not of `point_at`. `mint_rows` reaches
`from_aim` only with an exact perpendicular. The code is identical on
main `289bf39827`; what changes here is that main's readers charged a
frame's measured defect and this PR's read it as a rotation uncharged.
In the workspace today no kernel reader is handed a `point_at` frame.

**M2 — MINOR, DEMONSTRATED, sure. `renormalized` stores frames past the
9u keep, and they move when measured again.** It normalizes each axis
alone (`:2004`), with no keep. On frames the door stores, 18,551 of
22.8M come out with exact Gram past 9u (worst 10.07 u), and every one
changes bits under `compose(identity)` or the door. The 8u bound holds
(worst 6.77 u). Called at `editor-core/src/mate/value.rs:623`. Claim 2's
"any stored frame past 9u is a defect" is met here; the idempotence
rows do not draw this mint.

**M3 — MINOR, BY-INSPECTION, sure. The fix repeats the shape it
closes.** Delta 3 found two raw-cross mints the idempotence claim did
not reach; pass 4 names "the two mints that cross two axes" and wraps
those two, leaving the third (`from_aim`, M1) and the normalizing mint
(M2). The roster of mints the keep covers is a sentence in the module
doc and three hand-picked pins, not something a new mint is held to.

**N1 — NIT, BY-INSPECTION, likely.** `kept_cross`'s doc says a
normalized cross "keeps its bits" when measured again. Normalizing
mends only the cross's own norm; that the frame then passes the keep on
its other five entries is measured (0 past 9u in 40M per mint), not
argued.

**N2 — NIT, BY-INSPECTION, sure.** The sidecar re-pin's reason is two
causes: the committed line was already stale on main (main computes
`…327.1662161` / `1.55431223447522E-5`) and the keep moves it again. The
PR body says so; the commit's file change alone does not, and the row
stays red on main's four other bodies.

## Claims

- **1 — false, M1** (and M2 for a mint that reaches a stored frame
  without the keep). For the mints pass 4 names it holds.
- **2 — false on `point_at` and `renormalized`; holds elsewhere.** 40M
  draws each, twenty other mint paths (the squarings, `gram_schmidt`
  plain and near-parallel, the renormalized quarter turn of three
  sources and applied twice, `aimed`, rotation, inverse, compose,
  `carried_by`, the door, `spun_onto`, `spun_about`,
  `from_aim_and_reference`, `from_axis_and_reference`): worst exact Gram
  9.000 u, none past 9u, none moved by re-measuring.
- **3 — stands.** The round-trip row prints `climbed frame 26.81, worst
  26.81`; the pinned frame is the one my delta-3 climb found, asserted
  kept as given and above 26, under the row's 32, which the doc now
  calls an empirical ceiling. Nothing was loosened: the bound is the
  same 32. The `swept_elbow` mesh and STEP pins were shown forced in
  delta 3 (old digests return under revert).
- **4 — stands.** The diff changes two lines of `swept_elbow.expect` and
  no other sidecar; the values are the ones I read from this tree in
  delta 3; the row on head now lists only `cut_cylinder`, `boss_union`,
  `loft_prism`, `nonuniform_loft`, with main's values. See N2.
- **5 — stands.** The section probe (96,672 plane×cone and coaxial
  sections, `f64` and `Interval`, ε 1e-9 and 1e-12) is identical at
  `d8d40f9a7d` and at `164193d64e`, every case. Against main the moves
  are delta 3's, already accepted. The pass adds no refusal path:
  `kept_cross` and `keeps_its_bits` return no error.
- **6 — stands at the frozen head.** The plain-`f64` filter the pass
  added is gone at `39c7d605c9` (delta 4). `keeps_its_bits` compares the
  determinant's margin with the existing charge; the rows' 32 and 26 are
  test ceilings. Delta 4's N1 (the exact read's one rounded sum) is the
  only `f64` rounding left in the decision.

## Style lane

Questions exercised: does a fix mint a fresh instance of the defect it
closes (yes: M3); does each "every" name its domain (no: "every mint",
"every crossing mint", M1 and M2); does a doc's reachability claim match
the tree (no: `from_aim` through `point_at`, M1); is each new mechanism
held by a row that reds without it (yes for the three pinned crosses,
delta 4's mutants; no row for M1 or M2); does a re-pin state its reason
(yes in the body, N2). The three `work/green` rows the pass files read
as findings with their citations, and `work.py lint` passes.

## Executed and read

Executed, release, on `d8d40f9a7d`: the probe beside this file
(`zz_d5_probe.rs.txt`: 22 mint paths at 40M draws, `point_at` by width,
`point_at` through the door); the round-trip row; the sidecar row; the
section probe at two ε, joined by case id against delta 3's tables;
`work.py lint`. Read: the pass's whole diff, the module doc, both
callers, the PR body. Not done: the slow set for this range; whether any
path outside the workspace's Rust (bindings) reaches `point_at`.
