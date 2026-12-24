#!/usr/bin/env python3
"""Tokens and active time of one phase, from this machine's session transcripts.

usage: phase_usage.py <start> <end>     (UTC, e.g. 2026-12-24T06:47:00Z)

Sums the harness's own usage figures, each API message once, over every
transcript under ~/.claude/projects (subagents' too). Prints counts only.
"Active" leaves out every gap between two events longer than ten minutes.
"""
import glob
import json
import os
import sys
from datetime import datetime

KEYS = ("input_tokens", "output_tokens", "cache_creation_input_tokens", "cache_read_input_tokens")


def main(start, end):
    seen, models, stamps = {}, {}, []
    root = os.path.expanduser("~/.claude/projects")
    for path in glob.glob(root + "/**/*.jsonl", recursive=True):
        with open(path, errors="replace") as lines:
            for line in lines:
                try:
                    d = json.loads(line)
                except ValueError:
                    continue
                t = d.get("timestamp")
                if not isinstance(t, str) or not start <= t <= end:
                    continue
                stamps.append(t)
                m = d.get("message")
                if d.get("type") != "assistant" or not isinstance(m, dict) or not m.get("usage"):
                    continue
                # A message is logged once per block; its last line has the final count.
                seen[m.get("id")] = m["usage"]
                models[m.get("id")] = m.get("model")
    total = {k: sum(u.get(k) or 0 for u in seen.values()) for k in KEYS}
    at = [datetime.fromisoformat(t.replace("Z", "+00:00")) for t in sorted(stamps)]
    active = sum(g for g in ((b - a).total_seconds() for a, b in zip(at, at[1:])) if g <= 600)
    print("messages", len(seen), "models", sorted({str(m) for m in models.values()}))
    print(total)
    if at:
        print("first", at[0].isoformat(), "last", at[-1].isoformat(), "active minutes", round(active / 60))


main(*sys.argv[1:3])
