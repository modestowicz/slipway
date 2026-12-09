# Tagging policy

0.1.0 tag was introduced in this repo to deploy the product page at github pages with github actions. What should be the tagging policy now?

## Decisions

- Versions follow semver, pre-1.0: a minor bump (`0.Y.0`) for new features or a phone protocol change, a patch bump (`0.y.Z`) for fixes only.
- Tags are manual, by milestone: the user tags `main` on the Mac when it holds enough to ship. Features merge without a tag. `release.yml` stays as it is.
- `npm run version:set X.Y.Z` sets the version in every manifest and lock file. Committing and tagging stay manual.
- A change of `VERSION` in `crates/slipway-link/src/lib.rs` needs a minor bump and a release right after the merge. `pages.yml` enforces it: it does not deploy while `VERSION` differs from the one in the latest `v*` tag, and it also runs on a `v*` tag push, so the new phone app goes live with the release.
