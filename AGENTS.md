# Tally — Agent Entrypoint

Read and follow **`.agents/AGENTS.md`** for this repository's conventions.

Critical release rule summary:

- One long-lived branch: `main`. All releases are tags on `main`; never create
  `stable` or `beta` branches.
- Tag format `v<semver>` must match `Cargo.toml` `version`.
- Tags containing `-` (`-alpha.N`, `-beta.N`, `-rc.N`) are GitHub pre-releases;
  plain `vX.Y.Z` tags are stable releases. Pushing a `v*` tag triggers
  `.github/workflows/release.yml`, which sets `--prerelease` automatically.
- Between a beta/rc tag and its stable tag, only fixes may land on `main`.
- Never bump versions, tag, or publish releases unless the user explicitly
  asks for a release.
