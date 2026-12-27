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

## Tag and Release Notes Rules (MUST follow)

Tag names, tag messages, and release notes are part of the public API. Follow
these rules exactly.

### Tag naming

- Format: `vMAJOR.MINOR.PATCH` for stable, or
  `vMAJOR.MINOR.PATCH-alpha.N` / `-beta.N` / `-rc.N` for pre-releases.
- Always lowercase, always the `v` prefix, no spaces, no build metadata
  (`+build`), no custom prefixes like `release-`.
- Prerelease number `N` starts at `1` and increases by one for each new
  pre-release of the same version (`beta.1`, `beta.2`, ..., `rc.1`).
- The tag minus the leading `v` MUST equal `version` in `Cargo.toml` before
  tagging, and `Cargo.lock` must be updated in the same commit.
- Never reuse a tag name after it has been pushed. Never move, delete, or
  force-push a released tag; if a pre-release is wrong, publish the next
  `-beta.N+1` / `-rc.N+1` tag.

### Annotated tag message

- Always create an **annotated** tag with `git tag -a`. Lightweight tags are
  not allowed for releases.
- Tag message format (first line identical to the release title):

  ```
  Tally vX.Y.Z-beta.N

  <One-line summary of what this release is, in English, imperative or noun phrase.>
  ```

  Example: `Tally v0.1.0-beta.1` / `First public pre-release: dashboard, Kanban, Markdown editor, search.`
- Do not put the full changelog in the tag message; the full notes live in the
  release notes file below.

### Release notes file

- Every release tag MUST have a curated notes file at
  `docs/releases/<tag>.md` (for example `docs/releases/v0.1.0-beta.1.md`),
  committed to `main` **before** the tag is created. The file must exist at the
  tagged commit.
- Required structure, in English:

  ```markdown
  # Tally vX.Y.Z-beta.N

  One-paragraph summary (state clearly that it is a pre-release for pre-release versions).

  ## Highlights

  - User-facing changes, one bullet each.

  ## Fixes

  - Bug fixes since the previous release (omit if none).

  ## Known limitations

  - What does not work yet or caveats users must know.

  ## Install

  Short download/verify/extract/run instructions for the release assets.
  ```

- Keep notes user-facing (no internal refactors unless they affect users), no
  secrets or private information, and mention the actual assets attached to
  the release: `tally-<tag>-linux-x86_64.AppImage`,
  `tally-<tag>-linux-x86_64.tar.gz`, and `SHA256SUMS`.
- The release workflow uses `docs/releases/<tag>.md` as the GitHub Release
  body when it exists (falling back to generated notes only if missing).
  `.github/workflows/sync-release-notes.yml` syncs edits to the notes file on
  `main` to published releases and backfills a missing AppImage asset. Note
  that releases created with the workflow's `GITHUB_TOKEN` do not trigger
  `release` events for other workflows, so the push-to-main path is the
  reliable sync trigger.

### Release assets

Every tagged release builds and attaches:

- `tally-<tag>-linux-x86_64.AppImage` (self-contained Linux AppImage built
  with linuxdeploy from `packaging/tally.desktop` and `packaging/tally.png`);
- `tally-<tag>-linux-x86_64.tar.gz` (plain release binary);
- `SHA256SUMS` covering both artifacts.

## Release Commands

Pre-release (beta/rc):

```bash
# 1. Edit Cargo.toml: version = "0.2.0-beta.1"
# 2. Write docs/releases/v0.2.0-beta.1.md (see structure above)
cargo build --locked
git add Cargo.toml Cargo.lock docs/releases/v0.2.0-beta.1.md
git commit -m "chore(release): v0.2.0-beta.1"
git tag -a v0.2.0-beta.1 -m $'Tally v0.2.0-beta.1\n\nSecond public beta: <one-line summary>.'
cargo test --locked
git push origin main
git push origin v0.2.0-beta.1
# Pushing the tag runs .github/workflows/release.yml, which builds the
# tarball + AppImage and creates a GitHub Release with --prerelease.
```

Stable:

```bash
# 1. Edit Cargo.toml: version = "0.2.0" (drop the -beta/-rc suffix)
# 2. Write docs/releases/v0.2.0.md (see structure above)
cargo build --locked
git add Cargo.toml Cargo.lock docs/releases/v0.2.0.md
git commit -m "chore(release): v0.2.0"
git tag -a v0.2.0 -m $'Tally v0.2.0\n\nFirst stable release.'
cargo test --locked
git push origin main
git push origin v0.2.0
# Pushing the tag runs .github/workflows/release.yml, which builds the
# tarball + AppImage and creates a stable GitHub Release (no --prerelease flag).
```

If CI is unavailable and a release must be created manually, create the notes
file first and use `gh release create vX.Y.Z-beta.N dist/* --title "Tally
vX.Y.Z-beta.N" --notes-file docs/releases/vX.Y.Z-beta.N.md --prerelease`
(for pre-releases; omit `--prerelease` for stable). To rebuild assets for an
already-tagged release, run the Release workflow manually via
`workflow_dispatch` with the tag name; it uploads assets with `--clobber` and
keeps the prerelease flag.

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
