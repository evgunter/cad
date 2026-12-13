#!/usr/bin/env bash
# Reviewer mutants for PR 9159 (r2). Each: apply, run, restore.
cd /home/user/cad
W=~/.local/share/cad-work/review-9159-r2
C=crates/geom/src/curves/conic.rs; P=crates/geom/src/curves/conic/polynomial.rs; I=crates/geom-brep/src/intersect.rs
run() { # name file old new pkgfilter
  name=$1; f=$2
  python3 - "$f" "$3" "$4" <<'PY' || { echo "$name: APPLY FAILED" >> $W/mutants.txt; return; }
import sys; f,o,n=sys.argv[1:4]; s=open(f).read(); assert s.count(o)==1, s.count(o); open(f,'w').write(s.replace(o,n))
PY
  shift 4
  timeout 1500 cargo nextest run --no-fail-fast "$@" > $W/mut-$name.log 2>&1
  echo "$name: $(grep -E '^ *Summary' $W/mut-$name.log | tail -1) | killed-by: $(grep -E '^ *FAIL \[' $W/mut-$name.log | sed 's/.*) //' | sort -u | head -6 | tr '\n' ';')" >> $W/mutants.txt
  git checkout -q -- "$f"
}
: > $W/mutants.txt
run reseam $C '        if let Held::Arc { .. } = self.held {
            return *self;
        }
        let turn = sin.abs()' '        let turn = sin.abs()' -p geom
run turned $P '            Held::Arc { phase: (c0, s0) } => (x * c0 + y * s0, y * c0 - x * s0),' '            Held::Arc { .. } => (x, y),' -p geom
run offsets $C '    (-(c0 * d + s0 * s), c0 * s - s0 * d)
}' '    (-(c0 * d + s0 * s), c0 * s + s0 * d)
}' -p geom
run reach $C '(two * t0.abs().max(t1.abs())).min(two + two) + self.speed_lo() / self.speed_hi()' 'two' -p geom-brep -p topo -E 'test(carrier_resolution) | test(section_end_rows) | test(anchored)'
run readback $C '                p.norm() * self.speed_hi() / self.speed_lo()' '                T::zero() * p.norm()' -p geom-brep -p topo -E 'test(carrier_resolution) | test(section_end_rows) | test(anchored)'
run hold $I '    let held = one - c.abs() * T::from_f64(0.5);' '    let held = one;' -p geom-brep -E 'test(carrier_resolution) | test(intersect) | test(section)'
run step $I '    let s = r * wn * excess / c;' '    let s = T::zero() * (r * wn * excess / c);' -p geom-brep -E 'test(carrier_resolution) | test(intersect) | test(section)'
echo DONE >> $W/mutants.txt
