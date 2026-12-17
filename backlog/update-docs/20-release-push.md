---
status: done
---
# Release push

`CONTRIBUTING.md`, Release step 2, pushed only the tag and never said to push the version commit on `main`. Add `git push origin main` before the tag.

## Done when

- `grep -n "git push origin main" CONTRIBUTING.md` shows the new step 2.

## Result

Changed only `CONTRIBUTING.md`, Release step 2. A first version used an annotated tag and `git push --follow-tags`. The user chose to keep the separate tag push and only add the push of `main`.

- `grep` check: passed.
