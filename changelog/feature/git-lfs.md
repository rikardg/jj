Git LFS files can now be handled during checkout (smudge) and snapshot
(clean). LFS objects are fetched after `jj git fetch`/`clone` and pushed
before `jj git push`. Disabled by default; set `git.lfs = true` to enable it.
`jj git lfs track` enables it for the repo. Fetching and pushing LFS objects
requires `git-lfs` to be installed; snapshot and checkout do not.
