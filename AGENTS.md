# Tally — Agent Entrypoint

Read and follow **`.agents/AGENTS.md`** for this repository's conventions.

Critical release rule summary:

- One long-lived branch: `main`. All releases are tags on `main`; never create
  `stable` or `beta` branches.
- Tag format `v<semver>` must match `Cargo.toml` `version`; always use an
  annotated tag with message `Tally v<version>` plus a one-line summary
  (see `.agents/AGENTS.md` for the exact format).
- Every tag MUST have curated notes at `docs/releases/<tag>.md` committed
  before tagging; these become the GitHub Release body.
- Tags containing `-` (`-alpha.N`, `-beta.N`, `-rc.N`) are GitHub pre-releases;
  plain `vX.Y.Z` tags are stable releases. Pushing a `v*` tag triggers
  `.github/workflows/release.yml`, which publishes the pre-release flag and
  attaches the AppImage, tarball, and `SHA256SUMS` automatically.
- Between a beta/rc tag and its stable tag, only fixes may land on `main`.
- Never bump versions, tag, or publish releases unless the user explicitly
  asks for a release.
