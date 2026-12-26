---
id: the-dimension-audit-still-calls-the-span-middle-naming-span-branch
kind: issue
title: The dimension audit still calls Span::turn_about_middle by its old name
status: open
opened: 2026-12-26
priority: P4
cost: C
---


`docs/predicate-dimension-audit.md`, in the paragraph that begins
"`Span::witness_params` asks a foot's place first", cites
`Span::branch`. That method is now
`geom_brep::curve_pair::Span::turn_about_middle`. The rename left the page
alone because open PR 10403 was editing it. Once that PR lands, change the one
name.
