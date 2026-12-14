# The departure unit's measurement: how it was run

## measure.sh

```bash
#!/bin/bash
export CARGO_BUILD_JOBS=3 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/sd-target
PKGS="-p topo -p geom-brep -p sweep -p editor-core -p step-import"
variant() {
  local dir=$1 label=$2 probe=$3
  cd "$dir"
  for eps in 1e-9 1e-12; do
    if [ -n "$probe" ]; then export SD_PROBE=/home/user/sd-logs/m/probe-$eps.tsv; rm -f "$SD_PROBE"; else unset SD_PROBE; fi
    CAD_TOLERANCE_EPS=$eps cargo nextest run $PKGS --profile ci --no-fail-fast --test-threads 3 --status-level all --final-status-level none > /home/user/sd-logs/m/$label-$eps.log 2>&1
    echo "done $label $eps $(date -u +%H:%M)" >> /home/user/sd-logs/m/progress
  done
}
variant /home/user/sd-base base ""
variant /home/user/sd-head head ""
variant /home/user/sd-probe probe 1
echo ALLDONE >> /home/user/sd-logs/m/progress
```

## probe.sh

```bash
#!/bin/bash
export CARGO_BUILD_JOBS=3 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/sd-target
PKGS="-p topo -p geom-brep -p sweep -p editor-core -p step-import"
cd /home/user/sd-probe
cargo nextest run $PKGS --profile ci --no-run > /home/user/sd-logs/m/build-probe.log 2>&1
echo "built probe $(date -u +%H:%M)" >> /home/user/sd-logs/m/progress
for eps in 1e-9 1e-12; do
  export SD_PROBE=/home/user/sd-logs/m/probe-$eps.tsv; rm -f "$SD_PROBE"
  CAD_TOLERANCE_EPS=$eps cargo nextest run $PKGS --profile ci --no-fail-fast --test-threads 3 --status-level all --final-status-level none > /home/user/sd-logs/m/probe-$eps.log 2>&1
  echo "done probe $eps $(date -u +%H:%M)" >> /home/user/sd-logs/m/progress
done
echo ALLDONE >> /home/user/sd-logs/m/progress
```

## head.sh

```bash
#!/bin/bash
export CARGO_BUILD_JOBS=3 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/sd-target
PKGS="-p topo -p geom-brep -p sweep -p editor-core -p step-import"
cd /home/user/cad
cargo nextest run $PKGS --profile ci --no-run > /home/user/sd-logs/m/build-head2.log 2>&1
echo "built head2 $(date -u +%H:%M) $(git rev-parse --short HEAD) dirty=$(git status --short crates | wc -l)" >> /home/user/sd-logs/m/progress
for eps in 1e-9 1e-12; do
  unset SD_PROBE
  CAD_TOLERANCE_EPS=$eps cargo nextest run $PKGS --profile ci --no-fail-fast --test-threads 3 --status-level all --final-status-level none > /home/user/sd-logs/m/head-$eps.log 2>&1
  echo "done head2 $eps $(date -u +%H:%M)" >> /home/user/sd-logs/m/progress
done
echo HEADDONE >> /home/user/sd-logs/m/progress
```


## summarize.py

```python
#!/usr/bin/env python3
"""Summarize the departure unit's measurement: base against head test
outcomes per eps, and the probe's per-decision log (old lever's sign
beside the new door's verdict) per lane, predicate and carrier kind.

usage: summarize.py LOGDIR
"""
import collections, re, sys

d = sys.argv[1]
KIND = {1: "line", 2: "circle", 4: "ellipse", 8: "spiric/spline"}

def kinds(bits):
    bits = int(bits)
    return "+".join(v for k, v in KIND.items() if bits & k) or "-"

def num(x):
    """A logged length: an f64, or an Interval's enclosure read at its middle."""
    m = re.search(r"lo: ([^,]+), hi: ([^,]+),", x)
    if m:
        return (float(m.group(1)) + float(m.group(2))) / 2
    return float(x)

def outcomes(path):
    out = {}
    for line in open(path, errors="replace"):
        m = re.match(r"\s+(PASS|FAIL|SIGSEGV|SIGABRT|TIMEOUT)\s+\[.*?\]\s+\(.*?\)\s+(\S+ \S+)", line)
        if m:
            out[m.group(2)] = m.group(1)
    return out

for eps in ["1e-9", "1e-12"]:
    try:
        base, head = outcomes(f"{d}/base-{eps}.log"), outcomes(f"{d}/head-{eps}.log")
    except FileNotFoundError:
        continue
    moved = sorted(t for t in set(base) | set(head) if base.get(t) != head.get(t))
    print(f"## eps {eps}: {len(base)} base, {len(head)} head, {len(moved)} differ")
    for t in moved:
        print(f"  {t}: {base.get(t, 'absent')} -> {head.get(t, 'absent')}")

for eps in ["1e-9", "1e-12"]:
    try:
        rows = [l.rstrip("\n").split("\t") for l in open(f"{d}/probe-{eps}.tsv", errors="replace")]
    except FileNotFoundError:
        continue
    print(f"\n## probe eps {eps}")
    dep = collections.defaultdict(list)
    dec = collections.Counter()
    tests = collections.defaultdict(set)
    for r in rows:
        if r[0] == "departure" and len(r) >= 7:
            site = r[2].split("crates/")[-1]
            try:
                dep[(r[1], site, KIND.get(int(r[3]), r[3]))].append((num(r[4]), num(r[5]), num(r[6])))
            except ValueError:
                dep[(r[1], site, KIND.get(int(r[3]), r[3]))].append(None)
        elif r[0] == "decide" and len(r) >= 9:
            lane, name, k, kind, old, below, above, got = r[1:9]
            dec[(lane, name, kinds(k), kind, old, below, above, got)] += 1
            if len(r) > 9:
                tests[(lane, name, kinds(k), kind, old, below, above, got)].add(r[9])
    print("### departures: lane, site, carrier, n, old/below (min..max), above/below (min..max)")
    for key in sorted(dep):
        vals = [v for v in dep[key] if v and v[1] > 0]
        if not vals:
            print(f"  {key}: {len(dep[key])} (unread)")
            continue
        r1 = [o / b for o, b, a in vals]
        r2 = [a / b for o, b, a in vals]
        print(f"  {key}: n={len(dep[key])} old/below {min(r1):.4g}..{max(r1):.4g} above/below {min(r2):.4g}..{max(r2):.4g}")
    print("### per predicate: lane, predicate -> decisions, carriers seen, Between share, old-lever sign moved, straddles")
    per = collections.defaultdict(lambda: [0, set(), 0, 0, 0])
    for (lane, name, k, kind, old, below, above, got), n in dec.items():
        row = per[(lane, name)]
        row[0] += n
        row[1].add(k)
        row[2] += n if kind == "Between" else 0
        row[3] += n if old not in ("-", got) else 0
        row[4] += n if got == "Straddle" else 0
    for key in sorted(per):
        n, ks, between, moved, straddles = per[key]
        print(f"  {key}: n={n} carriers={sorted(ks)} between={between} moved={moved} straddles={straddles}")
    print("### decisions: lane, predicate, carriers, arm, old-sign, below, above, verdict: count")
    for key, n in sorted(dec.items()):
        mark = ""
        lane, name, k, kind, old, below, above, got = key
        if old not in ("-", got):
            mark = "  <-- MOVED"
        if got == "Straddle":
            mark += "  <-- STRADDLE"
        print(f"  {key}: {n}{mark}")
        if mark:
            for t in sorted(tests[key])[:6]:
                print(f"      {t}")
```

## mutants.py

```python
import subprocess, sys, os
R='/home/user/cad/'
M = {
 'M1-diameter-or-packed-norm': ('crates/geom-brep/src/extent.rs',
   '''            bounds: edge_reach_bounds(carrier, span, vertex, above),''',
   '''            bounds: if cover_is_exact(carrier) { edge_reach_bounds(carrier, span, vertex, above) } else { LeverBounds::Exact(edge_extent_inf(carrier, span.0, span.1)) },'''),
 'M2a-below-alone': ('crates/geom-brep/src/extent.rs',
   '''            let lower = decide_reported(names.0, margin(below), band)?;
            let upper = decide_reported(names.0, margin(above), band)?;''',
   '''            let lower = decide_reported(names.0, margin(below), band)?;
            let upper = lower;'''),
 'M2b-above-alone': ('crates/geom-brep/src/extent.rs',
   '''            let lower = decide_reported(names.0, margin(below), band)?;
            let upper = decide_reported(names.0, margin(above), band)?;''',
   '''            let upper = decide_reported(names.0, margin(above), band)?;
            let lower = upper;'''),
 'M3-greater-reach': ('crates/geom-brep/src/sector_shape.rs',
   '''            bounds: a.min(b),''',
   '''            bounds: LeverBounds::Between { below: a.below().max(b.below()), above: a.above().max(b.above()) },'''),
 'M4-straddle-as-zero-at-tip': ('crates/geom-brep/src/sector_shape.rs',
   '''            } if diag.margin.rejected_sign() == Some(along)''',
   '''            } if diag.margin.rejected_sign() == Some(along) || diag.predicate.is_some_and(|p| p.ends_with("_straddle"))'''),
}
M['M5-no-pivot-check'] = ('crates/geom-brep/src/sector_shape.rs', '''        assert!(
            own.read_from_one_point(next),''', '''        assert!(
            own.read_from_one_point(next) || true,''')
FILTER = "test(two_points) | test(another_point) | test(sector_shape) | test(departure) | test(wedge) | test(corner) | test(fate) | test(lesser) | test(reach)"
env = dict(os.environ, CARGO_TARGET_DIR='/home/user/sd-target', CARGO_INCREMENTAL='0', CARGO_BUILD_JOBS='3')
for name in sys.argv[1:] or M:
    f, old, new = M[name]
    src = open(R+f).read()
    assert old in src, name
    open(R+f,'w').write(src.replace(old, new))
    try:
        r = subprocess.run(['cargo','nextest','run','-p','topo','-p','geom-brep','--lib','--no-fail-fast','-E',FILTER], cwd=R, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        fails = sorted({l.split(')')[-1].strip() for l in out.splitlines() if l.strip().startswith('FAIL [')})
        summ = [l for l in out.splitlines() if 'Summary' in l or l.startswith('error')]
        print(name, summ[-1:] if summ else out[-500:], *fails, sep='\n  ', flush=True)
    finally:
        open(R+f,'w').write(src)
```

## probe.patch (the instrument, applied on a copy of the head; never merged)

```diff
diff --git a/crates/geom-brep/src/extent.rs b/crates/geom-brep/src/extent.rs
index f05c8e22f..1f286063c 100644
--- a/crates/geom-brep/src/extent.rs
+++ b/crates/geom-brep/src/extent.rs
@@ -883,7 +883,7 @@ impl<T: Real> LeverBounds<T> {
 /// ([`crate::sector_shape::CornerArm::of`]); a reader that wants the
 /// bounds themselves reads [`Self::bounds`].
 #[derive(Clone, Copy, Debug)]
-pub struct EdgeReach<T>(LeverBounds<T>);
+pub struct EdgeReach<T>(LeverBounds<T>, pub Option<(Lever<T>, u8)>);
 
 impl<T: Real> EdgeReach<T> {
     /// A line edge's reach from its vertex `base`: the distance to its
@@ -893,9 +893,10 @@ impl<T: Real> EdgeReach<T> {
     /// no lesser reach beside it hides.
     #[must_use]
     pub fn of_chord(base: Point3<T>, far: Point3<T>) -> Self {
-        Self(LeverBounds::Exact(Lever::of_consumed_extent(
-            UnitVec3::chord(far - base).1,
-        )))
+        Self(
+            LeverBounds::Exact(Lever::of_consumed_extent(UnitVec3::chord(far - base).1)),
+            None,
+        )
     }
 
     /// The bounds on the reach.
@@ -908,7 +909,13 @@ impl<T: Real> EdgeReach<T> {
     #[cfg(any(test, feature = "test-support"))]
     #[must_use]
     pub fn fixture(bounds: LeverBounds<T>) -> Self {
-        Self(bounds)
+        Self(bounds, None)
+    }
+
+    /// PROBE: the old lever and the carrier's kind bit.
+    #[must_use]
+    pub fn with_old(self, old: Lever<T>, kind: u8) -> Self {
+        Self(self.0, Some((old, kind)))
     }
 }
 
@@ -918,7 +925,7 @@ impl<T: SpanLocate> EdgeReach<T> {
     /// ([`edge_reach_bounds`]).
     #[must_use]
     pub fn of_edge(carrier: &Curve3<T>, span: (T, T), vertex: Point3<T>, above: Lever<T>) -> Self {
-        Self(edge_reach_bounds(carrier, span, vertex, above))
+        Self(edge_reach_bounds(carrier, span, vertex, above), None)
     }
 }
 
diff --git a/crates/geom-brep/src/sector_shape.rs b/crates/geom-brep/src/sector_shape.rs
index 5e54f5657..c750ec538 100644
--- a/crates/geom-brep/src/sector_shape.rs
+++ b/crates/geom-brep/src/sector_shape.rs
@@ -174,21 +174,25 @@ pub fn rung_words(predicate: &str) -> Option<&'static str> {
 /// let _ = arm.0;
 /// ```
 #[derive(Clone, Copy, Debug)]
-pub struct CornerArm<T>(LeverBounds<T>);
+pub struct CornerArm<T>(LeverBounds<T>, Option<(Lever<T>, u8)>);
 
 impl<T: Real> CornerArm<T> {
     /// The arm of the corner between two bounds with reaches `own` and
     /// `next`: the lesser at each bound.
     #[must_use]
     pub fn of(own: EdgeReach<T>, next: EdgeReach<T>) -> Self {
-        Self(own.bounds().min(next.bounds()))
+        let old = match (own.1, next.1) {
+            (Some((a, ka)), Some((b, kb))) => Some((a.min(b), ka | kb)),
+            _ => None,
+        };
+        Self(own.bounds().min(next.bounds()), old)
     }
 
     /// The arm stated outright, for a row with no corner to read.
     #[cfg(any(test, feature = "test-support"))]
     #[must_use]
     pub fn fixture(bounds: LeverBounds<T>) -> Self {
-        Self(bounds)
+        Self(bounds, None)
     }
 }
 
@@ -207,6 +211,38 @@ impl<T: Decide> CornerArm<T> {
         margin: impl Fn(Lever<T>) -> Margin<T>,
         band: Band,
     ) -> Result<Decided, Indeterminate> {
+        if let Ok(path) = std::env::var("SD_PROBE") {
+            use geom_core::k_stats::decide_reported;
+            let word = |r: Result<Decided, Indeterminate>| match r {
+                Ok(d) => format!("{:?}", d.sign),
+                Err(_) => "Esc".to_owned(),
+            };
+            let (old, kinds) = match self.1 {
+                Some((l, k)) => (word(decide_reported(names.0, margin(l), band)), k),
+                None => ("-".to_owned(), 0),
+            };
+            let below = word(decide_reported(names.0, margin(self.0.below()), band));
+            let above = word(decide_reported(names.0, margin(self.0.above()), band));
+            let kind = match self.0 {
+                LeverBounds::Exact(_) => "Exact",
+                LeverBounds::Between { .. } => "Between",
+            };
+            let got = match decide_at_lever(names, self.0, &margin, band) {
+                Ok(d) => format!("{:?}", d.sign),
+                Err(e) if e.predicate == Some(names.1) => "Straddle".to_owned(),
+                Err(_) => "Esc".to_owned(),
+            };
+            let lane = if std::any::type_name::<T>().contains("Interval") { "Interval" } else { "f64" };
+            let test = std::thread::current().name().unwrap_or("?").to_owned();
+            let line = format!(
+                "decide\t{lane}\t{}\t{kinds}\t{kind}\t{old}\t{below}\t{above}\t{got}\t{test}\n",
+                names.0
+            );
+            use std::io::Write;
+            if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(path) {
+                let _ = f.write_all(line.as_bytes());
+            }
+        }
         decide_at_lever(names, self.0, margin, band)
     }
 
diff --git a/crates/topo/src/star/departure.rs b/crates/topo/src/star/departure.rs
index 7452b6650..61b38abc1 100644
--- a/crates/topo/src/star/departure.rs
+++ b/crates/topo/src/star/departure.rs
@@ -62,11 +62,41 @@ impl<T: Decide> Departure<T> {
     /// # Errors
     ///
     /// [`StarFault::NullEdge`]: the edge has no certified curve.
+    #[track_caller]
     pub(crate) fn of(
         body: &Body<T>,
         vertex: VertexKey,
         he: HalfEdgeKey,
     ) -> Result<Self, StarFault> {
+        let site = std::panic::Location::caller();
+        let d = Self::of_inner(body, vertex, he)?;
+        let kind: u8 = match d.behind {
+            Behind::LineEdge { .. } => 1,
+            Behind::CurvedEdge { arc, .. } => match (arc.and_then(|a| a.circle()), arc) {
+                (Some(_), _) => 2,
+                (None, Some(_)) => 4,
+                _ => 8,
+            },
+        };
+        let old = d.support().lever();
+        let d = Self { reach: d.reach.with_old(old, kind), ..d };
+        if let Ok(path) = std::env::var("SD_PROBE") {
+            let b = d.reach.bounds();
+            let lane = if std::any::type_name::<T>().contains("Interval") { "Interval" } else { "f64" };
+            let test = std::thread::current().name().unwrap_or("?").to_owned();
+            let line = format!(
+                "departure\t{lane}\t{}:{}\t{kind}\t{:?}\t{:?}\t{:?}\t{test}\n",
+                site.file(), site.line(), old.length(), b.below().length(), b.above().length()
+            );
+            use std::io::Write;
+            if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(path) {
+                let _ = f.write_all(line.as_bytes());
+            }
+        }
+        Ok(d)
+    }
+
+    fn of_inner(body: &Body<T>, vertex: VertexKey, he: HalfEdgeKey) -> Result<Self, StarFault> {
         let far = body.proven_half_edge_end(he);
         let base = body.resolve_vertex_point(vertex, Proven);
         let p_far = body.resolve_vertex_point(far, Proven);
```

## The re-measurement on the merged head

After merging the moved base (`d141a178a`, level with main) and building the arm's three conditions, base `d141a178a` against head, the same five crates' `ci` profile (`remeasure.sh`: each tree's `.rs` files touched so the shared target dir rebuilds them, the compile lines counted in its progress file). 1e-9: 13,643 base, 13,648 head, the only differences the rows added and renamed. 1e-12: the same, and `sweep`'s `a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta` red on both. 1e-6 (head): 13,648 passed. The per-decision probe was taken on the head before the merge and the three conditions (`probe-1e-9.md`, `probe-1e-12.md`).
