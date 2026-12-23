# port_trace.py <worktree>: put the refusal trace on a tree (measurement only)
import re,subprocess,sys,os
W=sys.argv[1]; P='/tmp/claude-0/s/759097838958/scratchpad/census/refusal-trace.patch'; f=W+'/crates/topo/src/injective.rs'
r=subprocess.run(['git','apply','--reject',P],cwd=W,capture_output=True,text=True)
rej=[x for x in ('injective.rs','validate.rs') if os.path.exists(f'{W}/crates/topo/src/{x}.rej')]
if 'validate.rs' in rej: sys.exit('validate.rs rejected')
s=open(f).read(); mark="// MEASUREMENT ONLY: the departure arm's non-certifying exits"
if mark in s: s=s[:s.index(mark)]
bad=0
if rej:
    R=open(f+'.rej').read(); bad=R.count('\n@@'); os.remove(f+'.rej')
cut=s.index('\n#[cfg(test)]\nmod ') if '\n#[cfg(test)]\nmod ' in s else len(s)
head,tail=s[:cut],s[cut:]
head=head.replace('return Err(Unpresented::Local(None))','return Err(local_at(line!()))').replace('.ok_or(Unpresented::Local(None))','.ok_or_else(|| local_at(line!()))').replace('unwrap_or(Unpresented::Local(None))','unwrap_or_else(|| local_at(line!()))').replace('.map_err(|_| Unpresented::Local(None))','.map_err(|_| local_at(line!()))')
# new Structural constructions
head,n=re.subn(r'(?<!=> )(?<!\| )Err\(Unpresented::Structural\((Stuck::[^()]*(?:\([^()]*(?:\([^()]*\))?[^()]*\))?)\)\)(?! *=>)',r'Err(structural_at(line!(), \1))',head)
s=head+tail+'\n'+open('/tmp/claude-0/s/759097838958/scratchpad/census/raw/trace_tail.rs').read()
open(f,'w').write(s); print('rejected hunks',bad,'new structural',n,'exit notes',head.count('exit_note('),'left',head.count('Unpresented::Local(None)'))
