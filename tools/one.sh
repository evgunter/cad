#!/bin/bash
# one.sh <bin> <test> <secs>: run one test alone, print its result and seconds
s=$(date +%s.%N); o=$(timeout "$3" "$1" --exact "$2" 2>&1); c=$?; printf '%s %s %.1f\n' "$2" $c $(echo "$(date +%s.%N)-$s"|bc)
[ $c != 0 ] && echo "$o" | grep -A3 "panicked at" | cut -c1-300
true
