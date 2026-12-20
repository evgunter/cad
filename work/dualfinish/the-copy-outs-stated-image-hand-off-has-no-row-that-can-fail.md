---
id: the-copy-outs-stated-image-hand-off-has-no-row-that-can-fail
kind: issue
title: The copy-out's stated-image hand-off to an OnPair rim's edge door has no row that can fail
status: open
opened: 2026-12-13
priority: P2
cost: M
---


## Finding

`topo::copy_out`'s `edge_earned` hands an `OnPair` edge the source's stored spline-side image (`Body::stated_pair_image`, mapped) as the edge door's stated image. With the hand-off deleted (`stated = None`), every copy-out row stays green:

- the slow corpus row (`a_dual_corpus_copies_out_to_its_plain_build`): the corpus holds no spline-side `OnPair` edge at rest;
- `sweep`'s `a_copied_on_pair_rim_is_certified_through_its_stated_image`: a lofted prism's cap rims restated `OnPair` (plane × spline wall, the class `onpair_rim_pcurves.rs` builds). The wall image the door derives without the hand-off is the stored one, bit for bit, so the certificate does not move.

**What stopped it inside the 40-minute box**: a witness needs an `OnPair` rim whose stored wall image differs from the one the door would derive. The M7-8 pillow (`euler.rs`'s `m7_8_pillow`) is an `Intersection`, not an `OnPair`. The loft's iso rims derive what they store.

## What would close it

Candidates: a split child of an arc rim, whose parent's image covers it (named in `EdgeCurve::recertify_stated`'s doc as the case the stated image exists for), or an `OnPair` rim whose stored image is a `General` net.

- 2026-12-20 — moved from BOXFINISH to DUALFINISH by the track split (BOXFINISH log, 2026-12-20).
