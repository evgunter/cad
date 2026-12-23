import sys,os,subprocess
S='/tmp/claude-0/s/804891962778/scratchpad/'
src=open(S+'count.py').read(); sys.argv=['x','/home/user/census-target-pr/debug/deps','/home/user/census-pr','m2']; exec(src.split("T=[r['test']")[0])
for t in open(S+'slow20.txt').read().split('\n'):
    if t:
        b,n=t.split(' ',1); e=dict(os.environ,NEXTEST_TEST_NAME=n,NEXTEST_BINARY_ID=b,RUST_MIN_STACK='8388608',CAD_PAIR_LOG=S+'pairs.tsv',CAD_COUNT_LOG=S+'asks-pair.tsv')
        subprocess.run([bins[b],'--exact',n],cwd=W+'/crates/'+b.split('::')[0],env=e,capture_output=True,timeout=1800)
