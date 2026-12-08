d='fork10/'
def rd(n): return open(d+n).read()
def forev(n):
    s=rd(n); i=s.index('## For Ev'); j=s.index('## For the orchestrator')
    return s[i:j].replace('## For Ev','',1).strip()
head=open('ev10/head.md').read()
def block(L,O):
    return f"""<details><summary>Designer {L}, for Ev, as written (first report, then each round's reply)</summary>

{forev(f'report-{L}.md')}

**After round 1 (shown {O}'s first report):**

{forev(f'round1-{L}.md')}

**After round 2 (shown {O}'s round 1 reply):**

{forev(f'round2-{L}.md')}

**After round 3 (shown {O}'s round 2 reply):**

{forev(f'round3-{L}.md')}

**After round 4 (shown the traces, not {O}'s reply):**

{forev(f'round4-{L}.md')}

**After round 5 (shown {O}'s round 4 reply):**

{forev(f'round5-{L}.md')}

</details>
"""
body=head+"\n"+block('A','B')+"\n"+block('B','A')+"""
🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
"""
open('ev10/body.md','w').write(body)
print(len(body))
