# Corners that rest on straight edges, meshed: review draws (PR 12237, the mesher's part)

Copy this directory to `analysis/review/` of a checkout of `3694b0f93009`, apply
`switch.patch` there, and from this directory:

    COUNT=60 cargo run      # scenes from FROM on; SAY=1 prints each body's records, or why it does not build

A scene is a block with a tool cut out of it whose straight edge lies in the block's
wall (half a cylinder, cone or spline tube, or a pocket with flat and bulged sides),
and boxes cut over parts of that line, so that corners rest on the edge. Each body is
meshed at four chords without the new points (`main`) and with them (`here`), and held
to `check_mesh`, `check_winding`, `check_volume`, edges that close by place, both STL
answers and a memo's second reading. `DELTA` sets one chord, `FAR` moves the scene,
`KIND` picks the tool (0 cylinder, 1 cone, 2 spline), `CAD_TOLERANCE_EPS` the
tolerance, and `SHORT=1` prints the thinnest triangles.

`cargo run ladder`: two boxes whose ends stand a hair apart on the line, the scene
whose STL is lost.
