import sys,os,subprocess
S='/tmp/claude-0/s/804891962778/scratchpad/'
os.environ['RERUN_BIN']='/home/user/census-bin-trial/';os.environ['RERUN_SRC']='/home/user/census-trial/crates/'
L=sys.argv[1:]; sys.argv=['x','/dev/null','x','1']
exec(open(S+'rerun.py').read().split("out=S+sys.argv[2]")[0].replace('/home/user/census-bin-m2/','/home/user/census-bin-trial/'))
for t in L:
    subprocess.run([B['sweep::all'][0],'--exact',t],cwd=W+'sweep',env=dict(os.environ,RUST_MIN_STACK='8388608',NEXTEST_TEST_NAME=t,CAD_COUNT_LOG=S+'k-asks.tsv',CAD_PAIR_LOG=S+'k-pairs.tsv'),capture_output=True)
