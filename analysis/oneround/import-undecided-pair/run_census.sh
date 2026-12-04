#!/usr/bin/env bash
# usage: run_census.sh <outdir>   (env passes through)
out=$1; mkdir -p "$out"; : > "$out/census.log"
while read -r f; do
  timeout 900 /home/user/oneround-impmeasure-target/debug/examples/orm_census "$f" >> "$out/census.log" 2>&1
  rc=$?
  [ $rc -ne 0 ] && echo "ORM PROCESS rc=$rc file=$f" >> "$out/census.log"
done < /root/.local/share/cad-work/oneround-impmeasure-scratch/corpus.txt
echo "ORM DONE" >> "$out/census.log"
