#!/bin/bash
# sweep.sh <profile>: every run of the probe but the largest, in order.
cd "$(dirname "$0")"; p=$1; r() { ./run.sh "$p" 590 "$@" >/dev/null; }
case $2 in
a) for n in 10 30 100 300; do CONNECT_MAX=0 r asm plain $n; CONNECT_MAX=0 r asm spring $n; done
   CONNECT_MAX=100000 r asm plain 300; for n in 1 3 10 30; do CONNECT_MAX=30 r asm spring $n; done ;;
b) CONNECT_MAX=100000 r asm plain 1000; CONNECT_MAX=0 r asm spring 1000; CONNECT_MAX=100000 r asm plain 3000; [ "$p" = noassert ] && CONNECT_MAX=0 r asm plain 10000 ;;
c) for k in plain spring spring-tour spring-1turn spring-12turn spring-coarse; do r single $k; done
   for k in spring-1turn spring-coarse spring-12turn; do for n in 10 30 100 300; do CONNECT_MAX=10 r asm $k $n; done; done ;;
d) for h in loops chain tools union; do for n in 10 25 50 100; do r holes $h $n; done; done; r holes loops 200; r holes loops 400 ;;
e) for g in 5e-4 5e-5; do for n in 1 2 5 10 30; do r near $n $g; done; done; r near 100 5e-4; r near 1 5e-4 2 ;;
f) for n in 10 100 300 1000; do CONNECT_MAX=0 r fam plain $n;  CONNECT_MAX=0 r fam spring $n; done ;;
g) r single spring embed; r single spring-1turn embed; r single kernel-bolt embed; r single kernel-tour embed ;;
s) # the timings again without the counting allocator (--features system-alloc)
   export OUT=$p-sysalloc
   for k in spring spring-1turn spring-12turn spring-coarse plain; do r single $k; done
   r single spring embed; r single kernel-bolt embed; r single kernel-tour embed
   for n in 10 30 100 300; do CONNECT_MAX=10 r asm spring $n; done; CONNECT_MAX=30 r asm spring 30
   for n in 100 300 1000 3000; do CONNECT_MAX=100000 r asm plain $n; done
   for h in loops chain tools union; do for n in 10 25 50 100; do r holes $h $n; done; done; r holes loops 400
   for n in 1 10 30 100; do r near $n 5e-4; done; r near 1 5e-5
   CONNECT_MAX=0 r asm spring 1000 ;;
esac
