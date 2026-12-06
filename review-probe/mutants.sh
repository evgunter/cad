#!/bin/bash
# usage: apply.sh <mutant> ; operates on head/crates/topo/src/boolean/slit.rs (restored from git first)
set -e
cd /tmp/claude-0/s/557428877588/scratchpad/head
git checkout -- crates/topo/src/boolean/slit.rs
f=crates/topo/src/boolean/slit.rs
case "$1" in
  M1) sed -i '619s/\.any(|c| matches!(c, Cell::Face(f) if rode.contains(f)))/.any(|c| false \&\& matches!(c, Cell::Face(f) if rode.contains(f)))/' $f ;;
  M2) sed -i '703s/crate::Fate::Divided(division)/{ let _ = division; crate::Fate::Kept { at: Cell::Face(face), copies: Vec::new() } }/' $f ;;
  M3) perl -0pi -e 's/    \.map_err\(\|refusal\| \{\n        let index = rows\[refusal\.record\(\) as usize\]\.1;\n        BooleanError::CarryRefused \{\n            row: super::RefusedRow::Parted,\n            refusal: refusal\.renumbered\(super::reduce::index\(index\)\),\n        \}\n    \}\)\?;/    ;\n    let Ok(landed) = landed else { return Ok(rows.to_vec()); };/' $f ;;
  M4) sed -i '695s/crate::Lineage::new().glued()/crate::Lineage::new()/' $f ;;
  M5) perl -0pi -e 's/(    if rows\.is_empty\(\) \{\n        return Ok\(Vec::new\(\)\);)/    if true { return Ok(Vec::new()); }\n$1/' $f ;;
  none) ;;
esac
git diff --stat
