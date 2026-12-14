# xPay Git migration

- Worktree `/Volumes/M2_1TB/xdev/xPay`, branch `checkpoint/baseline-gitmodules-ci`, HEAD `50df424fabf45f91d0372a155c72761a6ca4eab3`.
- Source `git@github.com:xpopit/xpay.git`. Destination and configured origin `git@github.com:xpopit/xpay.git`.
- Fetched the source branches and tags into an isolated bare repository. The destination already had four refs. The planned map reused source names when available and placed conflicting branches under `upstream/xpay/`.
- `git bundle verify .git/migration-xpay-20261209/xpay.bundle` exited 0 and reported complete history. `git bundle list-heads` listed 31 refs (25 branches and 6 tags). The adjacent `ref-map.tsv` records the exact migration map.
- `git push --porcelain` reported GH013 GitHub Push Protection for each of the 31 mapped refs. `git ls-remote --refs --heads --tags git@github.com:xpopit/xpay.git` exited 0. Ref comparison showed 0 of 31 source refs copied and all 4 existing destination refs preserved.
- Next action requires an owner decision on reviewing the flagged credentials in GitHub or authorizing migration with rewritten history. Application QA gates were not run because this is a Git migration.
