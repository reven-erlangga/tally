# Tally — Agent Guide

Tally is a local-first Markdown notes app with Kanban boards, written in Rust
with GPUI and GPUI Kit. This file defines rules every agent working in this
repository must follow, especially for releases.

## Release Policy (MUST follow)

Tally uses a **trunk + tags** release model. Do not invent a branching model.

1. **One long-lived branch: `main`.**
   - All work is committed to feature branches and merged into `main`.
   - Never create long-lived `stable`, `beta`, `alpha`, or `release` branches
     for normal releases.
   - `main` is the source of truth. There is no "merge to main at release
     time" step: the release commit is already on `main`.
2. **A release is a tag on `main` plus a GitHub Release.**
   - Stable and beta/rc are the same code line; they differ only by the tag
     suffix and the GitHub *pre-release* flag.
   - Never create a separate branch, PR, or merge to publish a release.
3. **Version must match the tag.**
   - Tag format is `v<semver>` matching `version` in `Cargo.toml` exactly
     (with the leading `v` removed).
   - Example: `Cargo.toml` `version = "0.2.0-beta.1"` -> tag
     `v0.2.0-beta.1`.
   - Run `cargo build` after bumping so `Cargo.lock` stays in sync.
4. **Pre-release vs stable is decided by the tag.**
   - Tag contains `-` (`-alpha.N`, `-beta.N`, `-rc.N`): GitHub Release MUST be
     marked **pre-release** (`.github/workflows/release.yml` does this
     automatically via `--prerelease`).
   - Plain `vX.Y.Z` (no `-`): stable GitHub Release, not pre-release. GitHub
     marks it as **Latest**.
   - Never use a pre-release tag for a stable release or vice versa.
5. **Feature freeze between beta/rc and stable.**
   - After tagging `vX.Y.Z-beta.N` or `vX.Y.Z-rc.N`, only fixes, docs, and
     release chores may land before `vX.Y.Z`. Do not merge new features into
     `main` in that window, because the stable tag will include them.
   - If `main` has already moved on with the next version's features and the
     old minor still needs a fix, cut a short-lived `release/X.Y` branch from
     the stable tag, cherry-pick the fix, and tag the patch there. This is the
     only allowed exception to rule 1.
6. **Never rewrite release history.**
   - Do not move, delete, or force-push a tag that has been published.
   - If a release is broken, fix forward with a new tag (`-beta.N+1`,
     `-rc.N+1`, or a patch version). Never silently retag.
7. **Do not release unless asked.**
   - Agents must not bump versions, create tags, push tags, or publish GitHub
     Releases unless the user explicitly asks for a release.
   - Normal code changes never bump `version` in `Cargo.toml`.
8. **Always verify before tagging.**
   - Run `cargo test --locked` and `cargo build --locked`; both must pass.
   - Keep `main` green: CI (`.github/workflows/ci.yml`) runs tests and build
     on pushes to `main` and on pull requests.

## Release Commands

Pre-release (beta/rc):

```bash
# 1. Edit Cargo.toml: version = "0.2.0-beta.1"
cargo build --locked
git add Cargo.toml Cargo.lock
git commit -m "chore(release): v0.2.0-beta.1"
git tag -a v0.2.0-beta.1 -m "v0.2.0-beta.1"
cargo test --locked
git push origin main
git push origin v0.2.0-beta.1
# Pushing the tag runs .github/workflows/release.yml, which builds the
# binary and creates a GitHub Release with --prerelease.
```

Stable:

```bash
# 1. Edit Cargo.toml: version = "0.2.0" (drop the -beta/-rc suffix)
cargo build --locked
git add Cargo.toml Cargo.lock
git commit -m "chore(release): v0.2.0"
git tag -a v0.2.0 -m "v0.2.0"
cargo test --locked
git push origin main
git push origin v0.2.0
# Pushing the tag runs .github/workflows/release.yml, which builds the
# binary and creates a stable GitHub Release (no --prerelease flag).
```

If CI is unavailable and a release must be created manually:
`gh release create vX.Y.Z-beta.N --prerelease --generate-notes` for
pre-releases, and without `--prerelease` for stable.

## Quick Reference

| Aspect | Beta / RC | Stable |
|---|---|---|
| Tag | `vX.Y.Z-beta.N`, `vX.Y.Z-rc.N` | `vX.Y.Z` |
| `Cargo.toml` | `X.Y.Z-beta.N` | `X.Y.Z` |
| GitHub Release flag | Pre-release checked | Not pre-release (Latest) |
| Branch | `main` | `main` |
| New features allowed before next tag? | No (fixes only until stable) | — |

## Project Notes

- UI labels are localized (English, Indonesian, Malay, Arabic/RTL) through
  `src/shared/i18n.rs`; do not hardcode user-facing strings.
- Feature folders live under `src/features/*`; shared state is `AppState` on
  the root `TallyApp` entity.
- Respect `settings.reduce_motion` for animations, including charts and
  progress rings.
- Do not commit local planning files (`PLAN.md` is gitignored) or modify the
  user's `~/.config/tally/settings.json` during tests.
