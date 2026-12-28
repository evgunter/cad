---
id: an-end-refused-as-an-arcs-past-eps-names-no-node
kind: issue
title: An edge end refused more than ε from a node says neither which node nor how far
status: open
opened: 2026-12-23
cost: E
priority: P3
---

An ℝ³ edge's end that stands more than ε from a cone's apex, or from a
crossing tangency, and within the 40 ε that a node is looked for in, is
read as an arc's (`ssi::certify::cube_ends`). The certificate then refuses
at the node, and its refusal says what the tube lacked
(`SsiError::TubeProbeSilent` is the one seen), and not that the end missed
a node, which node, or by how much. Whoever wrote the edge
cannot see that moving its end by the distance would certify it.

**Two apexes.** `cube_ends` takes the first operand's apex that stands
within the reach, and not the nearest. Where both cones' apexes do, 5 to
39 ε apart, an end within ε of the second reads against the first, and is
refused as an arc's. No edge is certified wrongly by it. With the nearest
apex read such an edge might certify; that has not been driven.

**What is owed:** a refusal that names the node and the distance measured,
and the nearest apex read, each with a row.
