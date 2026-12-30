"""nightly_tests.py <dir> <night a> <night b> <eps: default|least|1E-06> [n]: each test's seconds in two nightly suites.

<dir> holds the job logs as <night>-<job name>.log. The runner's CPU changes from
night to night, so each time is divided by its night's median ratio to the other
night over the tests of 1 s and more: "steady" is 1.0."""
import glob,re,statistics,sys
A=re.compile(r'\x1b\[[0-9;]*m')
R=re.compile(r'(PASS|FAIL|TIMEOUT|LEAK) \[\s*([\d.]+)s\] \(\s*\d+/\d+\) (\S+) (.*)')
def load(d,night,eps):
    t={}
    for f in glob.glob(f'{d}/{night}-*eps{eps}shard*.log'):
        for l in open(f,errors='replace'):
            m=R.search(A.sub('',l))
            if m: t[m[3]+' '+m[4].strip()]=max(t.get(m[3]+' '+m[4].strip(),0),float(m[2]))
    return t
d,a,b,eps=sys.argv[1:5]; n=int(sys.argv[5]) if len(sys.argv)>5 else 40
x,y=load(d,a,eps),load(d,b,eps)
c=[k for k in x.keys()&y.keys() if x[k]>=1 and y[k]>=1]
s=statistics.median(y[k]/x[k] for k in c)
print(f'{a}: {len(x)} tests {sum(x.values())/60:.0f} min; {b}: {len(y)} tests {sum(y.values())/60:.0f} min; median ratio {s:.2f} over {len(c)}')
new=[k for k in y if k not in x]; gone=[k for k in x if k not in y]
print(f'new tests {len(new)}: {sum(y[k] for k in new)/60:.0f} min; gone {len(gone)}: {sum(x[k] for k in gone)/60:.0f} min')
print('seconds lost at a steady machine')
for k in sorted(x.keys()&y.keys(),key=lambda k:x[k]-y[k]/s)[:n]: print(f'{y[k]/s-x[k]:8.1f} {x[k]:8.1f} {y[k]:8.1f} {k}')
print('longest new'); 
for k in sorted(new,key=lambda k:-y[k])[:n//2]: print(f'{y[k]:8.1f} {k}')
