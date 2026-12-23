cd /home/user/swp-all
res(){ for f in $(git diff --name-only --diff-filter=U); do case $f in */tests/all.rs) sed -i "/^<<<<<<< /d;/^=======\$/d;/^>>>>>>> /d" "$f"; git add "$f";; *.md|docs/*|work/*) git checkout --theirs -- "$f" 2>/dev/null && git add "$f" || git rm -q "$f";; esac; done; }
fin(){ res; U=$(git diff --name-only --diff-filter=U); if [ -n "$U" ]; then echo "CODE CONFLICT:"; for f in $U; do echo "  $f $(grep -c '^<<<<<<<' $f)"; done; return 1; fi; git commit -q --no-edit; }
[ -f $(git rev-parse --git-dir)/MERGE_HEAD ] && { fin || exit 1; }
for b in $BR; do
 git merge-base --is-ancestor origin/$b HEAD && continue
 git merge --no-edit -q origin/$b >/tmp/m.txt 2>&1 || { echo "conflicts in $b"; fin || exit 1; }; echo "merged $b"
done
