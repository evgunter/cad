---
id: a-refusal-in-a-cut-by-a-resting-tool-names-none-of-a-fused-cells-images
kind: issue
title: A refusal in a cut by a resting tool cites a fused cell (a merged face, a seam, a joined edge, a fused vertex or shell) by the null key, naming none of the tool cells it holds
status: open
opened: 2026-12-01
priority: P2
cost: M
parent: a-failed-boolean-hides-its-operands-and-marks-no-failure-site
---


Residue of `vgeom/resting-tool-site` (PR 7943), the richer answer its
review asked to file.

A subtract whose tool's solids rest on each other cuts against their
fused material. A refusal it raises has its `B` keys read back to the
tool's (`BooleanError::read_back_b`, `material::Through::images`).

A cell of the material that is several of the tool's is cited by the
null key, so the site says it cannot name it. Such cells are:
- a face holding faces of two solids;
- a seam;
- an edge a join made of two;
- a vertex the zip fused, or one minted at a crossing;
- a fused group's shell or solid.

That is honest, but the picture lights nothing there, where every image
is known: `Through::images`' row holds them (two faces for a seam, the
edges a crossing lies on, the `held` set for a face).

Repair: let a refusal carry every image of such a cell. A payload field
holds one key, so this needs a site carried beside the refusal (a
wrapping variant, or a site field on the error type), which changes how
callers match it. That is a design choice, not a mapping, and it waits
on a need: the viewer's site lane (`a-node-failure-carries-its-site-as-stable-names`,
then the picture) first lands with the null answer.
