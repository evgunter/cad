---
id: the-certificate-reads-a-held-plane-cone-pair-on-its-own-classifier
kind: issue
title: The section certificate reads a held plane × cone pair on its own classifier, beside the section value the join carries
status: open
opened: 2026-12-18
priority: P3
cost: M
---


Found by `sectcone/plane-cone-on-the-value` (U3, PR body).

## What

U3 has the glue door's section table hold plane × cone on the section
value, and the join carry it. `boolean::ops::pair_verdict` reads every
other held pair's certificate off the held section
(`section_cert::of_pair_section`); plane × cone it still reads on the
certificate's own cone × plane classifier (`section_cert::cone_pair`,
`cone_plane`), as before the pair was held. Reading it off the held
section refused sweep's
`a_cone_apex_on_a_plane_through_it::a_needle_apex_in_the_band_of_a_plane_builds`
(`FallbackExtentUnsupported`): the value reads the needle's apex in
band of the block's top as a touch at the apex (`Unminted(ApexTouch)`,
the `ConeApex` coincidence), which the certificate cannot clear with
no crossing event, where `cone_plane` reads no apex offset and clears
the essential loop.

So one face pair has two readings in one operation: the value's (the
join's) and the certificate's. They can disagree on the class near the
apex lane and near the parabola (`cone_plane` levers its aperture
margin from the apex and the plane over the overlap's ball, the value
from the apex over the operation's region).

## Done when

The certificate reads held plane × cone off the held section, with the
apex touch in band cleared as `cone_plane` clears it (or refused with a
row), and the needle row still builds.
