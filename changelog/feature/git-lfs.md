Git LFS files are now automatically handled during checkout (smudge) and
snapshot (clean). LFS objects are fetched after `jj git fetch`/`clone` and
pushed before `jj git push`. Enabled by default; set `git.lfs = false` to
disable. Requires `git-lfs` to be installed for network operations and
snapshot of LFS-tracked files.
