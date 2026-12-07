import sys
d='fork9/'
def rd(n): return open(d+n).read()
def between(s,a,b=None):
    i=s.index(a); j=s.index(b,i) if b else len(s)
    return s[i:j].strip()
A0=between(rd('report-A.md'),'## For Ev','## For the orchestrator').replace('## For Ev','',1).strip()
B0=between(rd('report-B.md'),'## For Ev','## For the orchestrator').replace('## For Ev','',1).strip()
A1=between(rd('round1-A.md'),'**For Ev unchanged except:**')
B1=between(rd('round1-B.md'),'**For Ev unchanged except:**')
A2=between(rd('round2-A.md'),'## For Ev','## For the orchestrator').replace('## For Ev','',1).strip()
B2=between(rd('round2-B.md'),"For Ev unchanged except, after answer A's")
A3=between(rd('round3-A.md'),'**3. To Ev:')
B3=between(rd('round3-B.md'),'**2. The clause sentence I would sign**')
head=open('ev9/head.md').read().replace('ROWSPR',sys.argv[1])
body=head+f"""
<details><summary>Designer A, for Ev, as written (first report, then what each round changed)</summary>

{A0}

**After round 1 (shown B's report):**

{A1}

**After round 2 (shown EMBED's unmerged branch):**

{A2}

**After round 3 (shown B's round-2 reply):**

{A3}

</details>

<details><summary>Designer B, for Ev, as written (first report, then what each round changed)</summary>

In this report "A", "B", "C" and "D" under "The answers" are its own options, not the designers.

{B0}

**After round 1 (shown A's report):**

{B1}

**After round 2 (shown EMBED's unmerged branch):**

{B2}

**After round 3 (shown A's round-2 reply):**

{B3}

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
"""
open('ev9/body.md','w').write(body)
print(len(body))
