---
id: a-drilled-ball-joined-with-a-post-and-a-plug-on-its-rim-refuses-as-a-kernel-defect
kind: issue
title: A drilled ball joined with a turned post that carries a plug standing on its rim refuses as a kernel defect
status: open
opened: 2026-12-29
priority: P2
cost: M
---

**Measured** on the branch that closes `a-drilled-ball-less-a-turned-post-panics-on-an-unnamed-operand-edge`, in the
kernel alone, ε 1e-9. That change touches no geometry, so main should refuse alike; it was not run there.

- A ball of radius 0.7 drilled along its poles (y) with radius 0.5. Its rims lie at y = ±√0.24.
- The tool is one body: a 1 × 1 post along x from -0.6 to 0.6, turned 30° or 45° about its own axis, joined with a plug
  of radius 0.5 that stands on the upper rim, from y = √0.24 to 1.5.

| Operation | Answer |
|---|---|
| Union, both orders | "the Boolean's result is not a finished body": two edges overlap and no record names it (`UnrecordedContact`, `EdgeEdgeOverlap`) |
| Cut and intersect, both orders | `CurvedPairUnsupported` at the interior-loop guard, the ball's face against a cap of the post |

The union's words send the user to report a kernel defect. With the plug ending at the rim from below, or running from
rim to rim, the union refuses as the cut does.

At 0° the unions build, and so does the ball less the tool.

Not traced. The plug's lower edge runs along the ball's rim, so that is the first place to look for the overlap.

## Done when

The union builds with its volume in both orders, or refuses in words that say what to change.
