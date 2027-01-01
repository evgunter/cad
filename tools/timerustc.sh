#!/bin/bash
# RUSTC_WRAPPER: run rustc, log "<cpu s> <wall s> <crate> <test?> <src>" per crate to $TRLOG
n=-; t=lib; s=-; p=
for a in "$@"; do [ "$p" = --crate-name ] && n=$a; [ "$a" = --test ] && t=test; case $a in crates/*.rs) s=$a;; esac; p=$a; done
TIMEFORMAT='%U %S %R'
exec 3>&1 4>&2
r=$( { time "$@" 1>&3 2>&4; } 2>&1 ); c=$?
[ $n != - ] && [ -n "$TRLOG" ] && echo "$r $n $t $s $c" >> "$TRLOG"
exit $c
