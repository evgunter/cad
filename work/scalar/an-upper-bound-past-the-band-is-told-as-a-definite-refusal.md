---
id: an-upper-bound-past-the-band-is-told-as-a-definite-refusal
kind: issue
title: Check 4's envelope is an upper bound, and past the band it refuses as a definite answer, which over a leaf is told as a proven flip
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by a designer weighing how a certified bound enters a margin
(2026-12-24), measured at the certificate and read on from there.

**What.** `envelope_verdict` (`crates/geom-brep/src/pcurve_cache.rs`)
decides check 4's envelope at the band and answers anything definite
past it as `PcurveCertifyError::ResidualExceeded`. The envelope is an
upper bound on the residual. One past the band shows that nothing was
certified, and never that the edge is off its face. DESIGN
`[tolerance.recourse]` (iv) calls a reading definite "only where that
value certainly lies there".

**Measured.** `run_projected_checks` at `Sym<Interval>`, a spline carrier
and its cylinder moved together by `x` in `[0, w]`, the image stored
before the move, band 1e-3 / 1e-2: at `w = 1e-4` both carriers certify, at
`w = 1e-3` the check is in band and its refusal is marked final
(`terminal_sliver`), and at `w = 1e-2` it is `ResidualExceeded`. It is one
shape, translated, so each member of the box certifies.

**What it costs, by reading and not run.** `classify_replay`
(`crates/editor-core/src/drive.rs`) settles a leaf whose node failed
after answering a decision otherwise than the witness: the leaf is
refused `FlipCrossing` and is not bisected. The envelope is a logged
verdict, `Zero` at the witness. So such a leaf would be told as a proven
flip where a split would certify it. A refusal marked final ends the same
way, as a terminal sliver.

**The same file has the mend elsewhere.** `net_bound_refusal` ends limb
2's upper bound that does not clear as a straddle of the band
(`EnvelopeRead::NetBoundStraddle`), "since an upper bound shows no miss".

**Done when** an upper bound past the band is undecided and splittable
wherever one is decided, with the measured case as a row and one leaf
through the drive; and the callers of `Margin::bound` are swept for the
same reading (17 or so in `crates/*/src`). Its first step is the row
through the drive, which says whether the cost above is real.

**Decided (2026-12-24).** A decision on a bare bound holds two ends of one
quantity and answers the sign on which they agree; otherwise it is one
undecided, splittable escalation over them. `Margin::bound` goes, so that no
site can take a definite sign from a lone upper bound. "Is a miss shown?" is
another question, with an answer type of its own. In work on
`scalar/a-bound-answers-the-side-it-bounds`.

`work/lever/a-spline-gaps-upper-bound-past-the-band-refuses-as-a-definite-evidence-miss.md`
is the same fault in `step-import`.
