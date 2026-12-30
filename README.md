<div align="center">

<img alt="Tally dashboard: overall progress, project summaries, status chart, activity history, and the Kanban task flow" src="docs/assets/dashboard.webp" width="100%">

### A local-first Markdown notes app with a dashboard and Kanban board, built in Rust with GPUI.

**[Releases](https://github.com/reven-erlangga/tally/releases)** · **[Issues](https://github.com/reven-erlangga/tally/issues)** · **[Source](https://github.com/reven-erlangga/tally)**

[![Release](https://img.shields.io/github/v/release/reven-erlangga/tally?include_prereleases&label=release&style=flat-square)](https://github.com/reven-erlangga/tally/releases)
[![Licence](https://img.shields.io/badge/licence-MIT-3a56c4?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024-orange?style=flat-square&logo=rust)](https://www.rust-lang.org)
[![GPUI](https://img.shields.io/badge/UI-GPUI-0f1116?style=flat-square)](https://gpui.rs)
[![Linux](https://img.shields.io/badge/platform-Linux%20Wayland%20%2F%20X11-2b313f?style=flat-square&logo=linux&logoColor=white)](#system-requirements)

</div>

> [!IMPORTANT]
> Tally is an early preview. Download the [latest pre-release](https://github.com/reven-erlangga/tally/releases), and don't rely on it as your only copy of anything important yet. Your notes live as plain Markdown files in a local vault folder (`~/tally` by default) — back that folder up yourself for now.

## Two ways to see your work

Most of the time you'll start on the Dashboard. When it's time to move tasks, open a project's Kanban board.

| | Dashboard | Kanban |
| --- | --- | --- |
| **Who it's for** | Getting the big picture in a few seconds | Moving notes through their stages |
| **What you get** | Overall progress ring, KPI cards, completion per project, status chart, activity history | Four status columns with drag-and-drop cards, grouped by project |
| **How you get there** | Click **Dashboard** in the sidebar or top bar | Click a project, a tag, **All Notes**, or a project card |
| **What it costs** | Nothing | Nothing |
| **The catch** | Shows a summary, not the cards themselves | Scoped to the project/tag you picked; no charts here |

## What it does

<img src="docs/assets/dashboard.webp" alt="The Tally dashboard beside the task flow columns" width="100%">

Tally keeps your notes and projects in one window. Everything is in the app: no browser tab, no account, no telemetry.

### A dashboard that summarizes your projects

The Dashboard opens first. It shows the whole workspace at a glance, using chart and progress components from GPUI Kit.

- **Overall progress** as a progress ring, plus counts of notes, projects, and work in progress.
- **Completion per project** with done/total notes and a percentage; click a project to open its Kanban.
- **Status breakdown** as a donut chart across Backlog, Todo, In Progress, and Done.
- **Activity history** of real changes: creating notes and projects, moving cards, checking off tasks, and editing.

### A Kanban board that moves by drag and drop

<img src="docs/assets/dashboard.webp" alt="Kanban columns with project-grouped cards at the bottom of the dashboard" width="100%">

- Four columns: **Backlog**, **Todo**, **In Progress**, and **Done**, with cards grouped by project.
- Drag a card to another column to change its status. The source card stays visible, a floating copy follows the cursor, and the target column lights up.
- Hover or drag feedback respects the **Reduce motion** setting, including column outlines, page transitions, and chart animations.

### Markdown notes with an editor

- Source, preview, and split editor modes.
- Headings, lists, tasks, quotes, callouts, code blocks, tables, images, and dividers rendered in preview.
- Toggle tasks directly from the preview; insert blocks from the toolbar.
- Card previews show excerpt, project, tags, due date, priority, and task progress.

### Find anything with Ctrl+K

- Global search across note titles, content, projects, and tags.
- Keyboard-driven palette: **↑/↓** to move, **Enter** to open, **Esc** to close.
- Works with **Ctrl+K** or **Cmd+K**.

### Four languages, right to left included

- English, Indonesian, Malay, and Arabic, with a full right-to-left layout when Arabic is selected.
- Theme: dark, light, or follow the system; five accent colours; three text sizes.
- Settings are stored in `~/.config/tally/settings.json`.

### No account, no tracking

- No sign-in, no usage data, no network calls.
- Your settings are plain JSON on your own machine.

### Your notes are plain files

- Every note is a Markdown file with YAML frontmatter (`title`, `status`, `priority`, `project`, `tags`, `due`) — readable and editable in any other editor.
- Notes live in one folder (`~/tally` by default; change `vault_path` in `~/.config/tally/settings.json`), with project colors/icons in `.tally/projects.json` and uploaded images in `assets/`.
- Unknown frontmatter keys are preserved: files touched by other tools keep their properties.

## Current status

Tally is at its first public pre-release. This table says what is ready and what is still being built.

| Feature | Status | Notes |
| --- | :---: | --- |
| Dashboard summary | Works | Progress ring, KPI cards, project completion, status donut, activity history |
| Kanban task flow | Works | Four columns, project grouping, drag-and-drop with drop target highlight |
| Markdown editor | Works | Source / preview / split modes, block toolbar, task toggles |
| Global search | Works | Ctrl+K / Cmd+K palette with keyboard navigation |
| Projects and tags | Works | Create projects with colour, filter by project or tag |
| Themes and accessibility | Works | Light / dark / system, five accents, font sizes, reduce motion |
| Localization | Works | English, Indonesian, Malay, Arabic (RTL) |
| File-vault storage | Works | Notes are Markdown files with YAML frontmatter in a local folder (`~/tally` by default); project registry in `.tally/projects.json` |
| Auto-update | Planned | Releases are downloaded manually for now |
| macOS / Windows | Not yet | Linux Wayland and X11 are the supported targets |

## How it's built

Tally has three layers.

| Layer | What it does |
| --- | --- |
| **App shell** | `TallyApp` owns the root entity, keyboard shortcuts, drag state, and routing between Dashboard, Kanban, Editor, and Settings. |
| **Features** | `src/features/*` holds self-contained UI and logic: dashboard, board, editor, search, shell, and vault. |
| **State and theme** | `AppState` holds notes, projects, filters, activity history, and settings; `src/shared/theme.rs` maps the active palette into GPUI Kit. |

See the [runtime architecture diagram](docs/architecture.html) — the core components, the path from a user action to a note on disk, external dependencies, and trust boundaries, generated from this repository.

### Who makes it

One person makes Tally, with AI assistance. This pre-release is built in the open on GitHub; reports and patches are welcome.

### What comes from other projects

Tally stands on the work of other open-source projects.

- **[GPUI](https://gpui.rs)**: the Rust UI framework from Zed, with Wayland and X11 platform backends.
- **[GPUI Kit](https://gpui-kit.com)** and **gpui-component**: chart, progress, button, switch, and other UI components.
- **[gpui-icons](https://github.com/Zedium/gpui-icons)**: the Lucide icon set.
- **Rust**: the language and toolchain (`cargo`).
- **serde / serde_json**: reading and writing settings.

### How changes get made

1. Changes are made on a branch and merged into `main`.
2. Releases are tags on `main`, not separate branches. Stable and pre-release come from the same branch.
3. Tags with a suffix (`v0.1.0-beta.1`, `v0.1.0-rc.1`) become GitHub **pre-releases**; a plain `v0.1.0` tag becomes the **stable** release.
4. Every tag has curated notes at `docs/releases/<tag>.md`. Pushing a `v*` tag runs the release workflow: it checks the tag against `Cargo.toml`, runs the test suite, builds the Linux binary and AppImage, attaches `SHA256SUMS`, and publishes the GitHub release automatically.
5. Between a beta/rc tag and its stable tag, only fixes land on `main`.
6. Every push to `main` and every pull request runs tests and a debug build in CI.

The full release policy lives in [`.agents/AGENTS.md`](.agents/AGENTS.md).

### What it has been tested on

- The developer's Linux desktop, running Wayland and X11.
- Headless GPUI test windows for the automated suite: 66 tests covering search, project creation, settings, localization/RTL, drag-and-drop, chart rendering, and dashboard vs Kanban routing.

If Tally runs, or doesn't run, on your setup, [open an issue](https://github.com/reven-erlangga/tally/issues) and say which distro and display server you use.

## System requirements

| | Minimum | Recommended |
| --- | --- | --- |
| System | Linux x86_64 | Linux x86_64 |
| Display | Wayland or X11 | Wayland or X11 with GPU acceleration |
| Memory | 4 GB | 8 GB or more |
| Storage | 100 MB | 500 MB (build cache and future vault) |
| Build tools | Rust toolchain (for building from source) | Stable Rust plus `pkg-config`, `clang`, `cmake` |

## Try it

> [!WARNING]
> Tally is still in beta. Notes are plain files in a local folder, but there is no backup or sync yet — copy your vault folder somewhere safe if the notes matter.

1. **Download** the Linux AppImage (or the tarball) from the [latest pre-release](https://github.com/reven-erlangga/tally/releases) together with `SHA256SUMS`.
2. **Verify** the download:
   ```sh
   sha256sum -c SHA256SUMS
   ```
3. **Run the AppImage**:
   ```sh
   chmod +x tally-v0.1.0-beta.1-linux-x86_64.AppImage
   ./tally-v0.1.0-beta.1-linux-x86_64.AppImage
   ```
   Or extract the plain tarball:
   ```sh
   tar -xzf tally-v0.1.0-beta.1-linux-x86_64.tar.gz
   ./tally
   ```
4. Pick a theme, accent, and language in **Settings**; press **Ctrl+K** to search.

## Building from source

You need Rust and the Linux development libraries for GPUI (Wayland/X11, xkbcommon, Fontconfig, OpenGL/Vulkan).

```sh
# Ubuntu / Debian
sudo apt-get install -y build-essential pkg-config clang cmake \
  libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libxcb1-dev libxcb-xkb-dev libxcb-render0-dev libxcb-shape0-dev \
  libxcb-xfixes0-dev libx11-dev libx11-xcb-dev \
  libfontconfig1-dev libfreetype6-dev libssl-dev libasound2-dev \
  libegl1-mesa-dev libgl1-mesa-dev libvulkan-dev

git clone https://github.com/reven-erlangga/tally.git
cd tally
cargo test --locked
cargo build --release --locked
./target/release/tally
```

Released binaries are built from these sources by the release workflow in [`.github/workflows/release.yml`](.github/workflows/release.yml), so anyone can check what went into them.

## Repository layout

| Path | What's in it |
| --- | --- |
| `src/app/` | Root entity `TallyApp`, `AppState`, settings, and integration tests |
| `src/features/dashboard/` | Dashboard summary: KPI cards, progress ring, status donut, project list, activity history |
| `src/features/board/` | Kanban columns, cards, drag ghost, and drop-target highlighting |
| `src/features/editor/` | Markdown source/preview editor and toolbar |
| `src/features/search/` | Search query matching and the Ctrl+K palette |
| `src/features/shell/` | Header, sidebar, settings page, and project modal |
| `src/features/vault/` | Note/project models, Markdown parser, YAML frontmatter, disk storage, seed data, and activity log |
| `src/shared/` | Localization catalogues (`i18n.rs`), theme palette, and small UI helpers |
| `docs/assets/` | The images on this page |
| `.github/workflows/` | CI and tag-driven release workflows |
| `.agents/` | Repository conventions and release policy for contributors and agents |

## Roadmap

- [x] Dashboard summary: progress ring, KPI cards, project completion, status donut
- [x] Kanban task flow with drag-and-drop and drop-target highlighting
- [x] Markdown editor with source/preview/split modes and block toolbar
- [x] Global search via Ctrl+K / Cmd+K
- [x] Projects, tags, and activity history
- [x] Four languages: English, Indonesian, Malay, Arabic (RTL)
- [x] Light/dark/system themes, five accents, font sizes, reduce motion
- [x] Tag-driven pre-release and stable release pipeline with AppImage artifacts
- [x] **Now:** First public pre-release (`v0.1.0-beta.1`)
- [x] File-vault storage: Markdown files with YAML frontmatter on disk
- [ ] **Next:** Auto-update, more platforms, plugin/theme packs

## Contributing

Help is welcome, and so are bug reports.

- Ask questions and suggest ideas in [Issues](https://github.com/reven-erlangga/tally/issues).
- Report bugs with your distro, display server (Wayland or X11), and steps to reproduce.
- Before opening a pull request, run `cargo test --locked` and `cargo build --locked`.
- Found a security problem? Please don't open a public issue; report it privately through GitHub Security Advisories instead.

## Licence

Tally's own code is licensed under the [MIT Licence](LICENSE). Dependencies keep their own licences.
