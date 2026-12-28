---
id: the-guard-reads-plane-cone-on-its-own-classifier
kind: issue
title: The interior-loop guard reads a plane × cone pair on the certificate's own classifier at the face pair's reach, not the held value
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Filed by the pair's-own-reach unit (`sectcone/pair-own-reach`), found while surveying the readers of a held plane × cone pair.

## What

The interior-loop guard (`crates/topo/src/boolean/ops.rs` `pair_verdict`, `ops.rs:3188`, its filter at `ops.rs:3285`) filters a held plane × cone pair out (`.filter(|_| !plane_cone)`) and certifies it on the certificate's own classifier (`section_cert::classify_known`, `crates/topo/src/boolean/section_cert.rs:909`) at the face pair's reach (`overlap_reach`), because that classifier reads no apex offset: "the value's touch at an apex in band of the plane is no component count the certificate can clear with no crossing event". So the guard reads plane × cone a second time, at another reach, beside the held value the join carries.

## Done when

The guard reads the held plane × cone section (its components, or its refusal), as it reads every other held pair, and the apex touch that kept it off is cleared or refused on that reading.
