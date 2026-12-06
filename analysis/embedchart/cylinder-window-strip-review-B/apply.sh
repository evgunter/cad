#!/bin/bash
# usage: apply.sh <mutant>; edits the tree in place
cd /home/user/cad
C=crates/topo/src/clearance.rs; I=crates/topo/src/injective.rs
case $1 in
  raw)  sed -i 's/vacuous(b, piece.surface, (x, y), &outside, posed)/vacuous(b, piece.surface, cell, \&outside, posed)/' $I ;;
  nogate) sed -i 's/b.loops.filter(|_| regular \&\& !periodic\[k\])/b.loops.filter(|_| !periodic[k])/' $I ;;
  nolift) sed -i 's/if cycle \&\& rows.is_none() {/if false \&\& cycle \&\& rows.is_none() {/' $C ;;
  metalways) sed -i 's/let read = if h.corners.iter().all(Option::is_some) {/let read = if true || h.corners.iter().all(Option::is_some) {/' $C ;;
  unmetalways) sed -i 's/let read = if h.corners.iter().all(Option::is_some) {/let read = if false \&\& h.corners.iter().all(Option::is_some) {/' $C ;;
  periodicu) sed -i 's/b.loops.filter(|_| regular \&\& !periodic\[k\])/b.loops.filter(|_| regular)/' $I ;;
esac
git diff --stat
