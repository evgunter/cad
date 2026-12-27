---
id: a-leaf-proves-hundreds-of-certificate-samples-that-it-did-not-need
kind: issue
title: A leaf that certifies without them has the symbolic tier prove 260 to 300 of its edges' certificate samples
status: open
opened: 2026-12-25
priority: P2
cost: M
---


Found by the review of PR 11227, in the certification draws (`probe/leaf-draws`, never merge) at ε 1e-9.
About one draw in a hundred certifies with the drive's ring attempt and without it, and takes 3 to 5 times as
long with it. Its time goes to proofs that the leaf certifies without.

**Measured**, a dev build, one draw at a time, the ring attempt's asks alone:

| draw | leaf without the ring | ring asks | different ones | their time | the dearest |
|---|---|---|---|---|---|
| 7101 #16 | 3.4 s | 608 | 300 | 7.7 s | 10 ms |
| 7102 #55 | 3.0 s | 520 | 260 | 5.2 s | 93 ms |
| 7102 #16 | 3.0 s | 520 | 260 | 4.8 s | 10 ms |
| 7102 #67 | 2.5 s | 520 | 260 | 4.9 s | 10 ms |
| 7103 #71 | 2.3 s | 564 | 280 | 3.1 s | 10 ms |

The leaf's own time is of a run beside three others. Nearly all of the asks are proved. A second ask of one
expression costs nothing, as the attempt's memo answers it. In 7102 #55 the time is spent in
`geom_brep::CertifyRead::OnSurface1` (184 asks, 1.9 s) and `OnSurface2` (184, 1.1 s),
`CertifyRead::EndpointEnd` (24, 0.9 s) and `ChartIncidence::Line` (22, 0.6 s): the samples of an edge's
certificate against its two surfaces.

**Why they are not needed.** Without the ring attempt each of these is settled all the same, and the leaf
certifies on that. The proof changes the receipt and not the verdict.

**It is not the zero of a number.** The ring is asked of a zero that the number has decided only for a caller
that keeps the proof (PR 11227), and the asks are as many as before that rule: these numbers are open. Over
the box, `Sym`'s decision asks the identity test first, the ring attempt at its end, and then the read door,
which reads the expression to first order (`sym.rs`, `decide_sign`). So the read door settles them (read, not
measured) after the dear attempt has been made.

**A leaf that is still refused can cost far more.** Of 40 blocks with rounded edges (the review of PR 11227,
its harness's kind 3), most with twelve edges rounded went from under 1 s to 50 to 100 s, and are refused all the
same, later on. In one of them about 20 of 25 stack samples were outside the tier, in the leaf's own certificates:
it is the leaf that runs on. A study that splits pays it at each of its leaves.

**The question.** Whether the ring attempt can come after the read door: asked only where neither the number
nor the expression's first-order reading decides, and by a caller that keeps the proof. Or whether an edge's
certificate has to put each sample at all: a line on a plane is on it everywhere where its start and its
direction are, so two identities say what the samples say.

**Done** when the draws above take no more than twice what they take with no ring attempt, or this row says why
each sample has to be proved.
