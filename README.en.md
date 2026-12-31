<p align="center">
	<a href="README.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-30363D?style=for-the-badge" alt="Leer en español" /></a>
	<a href="README.en.md"><img src="https://img.shields.io/badge/English-238636?style=for-the-badge" alt="English (current language)" /></a>
</p>

<p align="center">
	<img src="assets/logo.png" alt="SkillDeck logo" width="140" />
</p>

<h1 align="center">SkillDeck</h1>

<p align="center">
	<a href="https://github.com/FranciscoFdez05/SkillDeck/releases/latest"><img src="https://img.shields.io/badge/version-1.1.0-3DDC97" alt="Version 1.1.0" /></a>
	<a href="https://github.com/FranciscoFdez05/SkillDeck/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/FranciscoFdez05/SkillDeck/ci.yml?branch=main&label=CI&logo=github" alt="CI status" /></a>
	<a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license" /></a>
</p>

<p align="center">
	<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 and 11" />
	<img src="https://img.shields.io/badge/architecture-x64%20%7C%20x86%20%7C%20ARM64-6E7681" alt="x64, x86 and ARM64 architectures" />
	<img src="https://img.shields.io/badge/Rust-1.95%2B-B7410E" alt="Rust 1.95 or later" />
</p>

SkillDeck is a desktop app to view, create, organize and improve your Claude Code skills. It shows the list on one side and the properties and contents on the other. It needs no server and no account of its own, has no telemetry and works offline, except for what uses Claude, installing plugins and checking for updates.

> [!NOTE]
> SkillDeck is an independent project. It is not an official Anthropic product, nor is it endorsed by Anthropic.

<p align="center">
	<img src="assets/preview.en.png" alt="SkillDeck main window" width="840" />
</p>

## ✨ Features ✨

### View and organize

- **Everything in one place:** personal, project, plugin and claude.ai synced skills, the ones that come inside Claude Code (`/init`, `/code-review`...) and legacy commands. Plugin, claude.ai and Claude Code skills are read-only.
- **Your skills and Claude's, kept apart:** choose **My skills** or **Built into Claude** above the list and, within each group, show only your favorites.
- **Search and filters** by name, description, origin, state and tags. Accents are ignored.
- **Tags and favorites:** stored in SkillDeck, without touching the skills. Favorites come first.
- **Repeated names:** warns you and explains which one Claude Code uses.
- **Usage:** how many times each skill was used and when, from the local Claude Code logs.
- **Tokens:** how many each skill has spent in total and on average per use, using the figures Claude Code records. Subagents are not included.

### Create and improve

- **Add skills:** write or paste the text, or upload a `.md`, a `.txt` or a `.zip` with the whole folder. SkillDeck adds any missing header and suggests a description. If the skill already exists, it asks before replacing it.
- **Full management:** create, edit, replace the contents, duplicate, rename, copy, move and delete. Deleted skills go to the Recycle Bin.
- **Enable and disable** without moving the skill, using the official `skillOverrides` setting.
- **Editor with preview**, a field form and templates. It only changes what you touch and keeps fields it does not know.
- **Automatic review:** invalid header, vague or long description, missing files and risky actions Claude could launch on its own.
- **Improve with AI:** Claude suggests changes and you choose which ones to apply.
- **Test which skill is triggered:** write a request and Claude says which one it would use and why, without running anything.
- **Cleanup:** gathers the enabled skills you have not used for 60 days, the ones with errors, the ones with repeated names and the most expensive ones, so you can disable them in one go.

### Protect and share

- **History:** a backup before every change, with comparison and restore.
- **Versions:** save a skill as v1, v2..., with a note, and compare or go back to any of them.
- **Import and export** as `.zip`. Before importing, it shows every file and flags scripts, automatic commands and permissions. It runs nothing.
- **Back up all your skills** to a single `.zip`, without the ones from Claude or plugins, and restore them from the app itself.

### Set up Claude Code

- **Instructions:** edit your `CLAUDE.md` files with example blocks or your own, and create rules that are only read with certain files.
- **Memory:** view the `CLAUDE.md` of each project (the one `/init` creates) and fix or delete the notes Claude saves on its own (the ones in `/memory`).
- **Subagents:** create and edit your personal and project ones, with warnings when Claude Code is not going to load them.
- **Permissions:** decide what Claude can do without asking, with warnings about dangerous rules and rules that do nothing.
- **Plugins:** enable, disable and install the ones in the catalogs Claude Code has downloaded.
- **Context:** estimates how many tokens Claude reads at the start of every session, so you know what to trim.
- **Settings:** automatic memory, language, style, effort and commit signature.

The interface is available in Spanish and English, with light and dark themes.

## 🖥 Requirements

To use it:

| To | You need |
|---|---|
| Open SkillDeck | Windows 10 or 11 (x64, ARM64 or x86) with OpenGL 2.0 or later |
| See the skills built into Claude Code | Claude Code installed. SkillDeck opens it for a moment, with no window, to ask for the list; it uses no quota |
| **Improve with AI** and **Test which skill is triggered** | Claude Code installed and signed in, plus an internet connection. They use your account's quota |
| Install plugins | Claude Code installed and an internet connection |

To build it:

- [Rust](https://rustup.rs) 1.95 or later.
- The Visual Studio C++ tools.
- [Inno Setup 6](https://jrsoftware.org/isinfo.php), only to create the installers.

## 📦 Installation guide ⚙

### Installer (recommended)

1. Download the installer for your computer from [Releases](https://github.com/FranciscoFdez05/SkillDeck/releases/latest). If in doubt, choose x64.
2. Open it and follow the steps. It installs for your user, without administrator rights.
3. Find SkillDeck in the Start menu.

| Computer | Installer | Portable |
|---|---|---|
| 64-bit Intel or AMD (most common) | `win-x64-setup` | `win-x64-portable` |
| 64-bit ARM (Snapdragon) | `win-arm64-setup` | `win-arm64-portable` |
| 32-bit Intel or AMD | `win-x86-setup` | `win-x86-portable` |

To update, use **Help > Check for updates > Update now** or run the new installer. It keeps your settings, tags, favorites and history. Uninstalling does not delete them either.

### Portable

1. Download the portable `.exe` for your computer.
2. Put it in a folder you can write to and open it.

It is a single file that works without installing anything. It keeps everything in the `data` folder beside it. To update, use **Help > Check for updates > Update now**, which keeps the file name, or replace the `.exe` and keep that folder.

### SmartScreen warning

The executables are not signed, so Windows may show a warning: click **More info > Run anyway**. To check your download, compare this result with the line for that file in `SHA256SUMS`:

```powershell
Get-FileHash .\SkillDeck-1.1.0-win-x64-setup.exe
```

### Build from source

```powershell
git clone https://github.com/FranciscoFdez05/SkillDeck.git
cd SkillDeck
cargo build --release
```

The app is created at `target\release\SkillDeck.exe`. To create the installers and the portable files in `target\dist`, with Inno Setup 6 installed:

```powershell
rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc
powershell -ExecutionPolicy Bypass -File scripts\package.ps1
```

## 📋 User guide 🕹

### First steps

1. When you open it, you will see your personal skills, the ones in `~/.claude/skills`.
2. To see the skills of a project, go to **Settings > Add project** and choose its root folder.
3. Click **Add skill** to create one or upload a file. You can also drag it onto the window.
4. Click **Edit** to change a skill. All other actions are in the **Skill** menu or under right-click.

### Actions

| To | Do this |
|---|---|
| Sort the list | Click a header |
| Mark a favorite | Click the star on its row |
| Add tags | **Skill > Tags** |
| Find out which skill takes precedence | Click **Repeated name** in the details |
| See the token breakdown | Click the total in the details |
| Replace the contents | **Replace contents**, in the editor or the **Skill** menu: paste a text or upload a `.md`, a `.txt` or a `.zip`. The `.zip` replaces the whole folder |
| Share a skill | **Skill > Export**. Whoever receives it opens it with **Import** and reviews the warnings before confirming |
| See what Claude knows about a project | **Claude memory** |
| Update SkillDeck | **Help > Check for updates**. If there is a new version, **Update now** downloads it from GitHub, installs it and opens the program again |
| Look for new versions on opening | **Settings > Updates**. It is off by default; unless you turn it on, GitHub is only contacted when you ask |

| Shortcut | Action |
|---|---|
| `Ctrl+F` | Search |
| `Ctrl+N` | Add skill |
| `Ctrl+S` | Save in the editor |
| `F5` | Read the skills again |

### The editor

<p align="center">
	<img src="assets/editor.en.png" alt="SkillDeck editor showing a review warning" width="840" />
</p>

- **Review** shows the warnings and takes you to their line.
- **Versions** saves the skill as it is, so you can come back to it later.
- **History** compares and recovers the automatic backups.
- **Improve with AI** sends the text of `SKILL.md` to Claude through your Claude Code. It warns you before starting, never asks for or stores keys, and saves nothing until you click **Save**.

### Set up Claude

<p align="center">
	<img src="assets/claude.en.png" alt="Set up Claude Code screen with the personal CLAUDE.md" width="840" />
</p>

1. Click **Set up Claude** and, under **Instructions**, choose **All projects** or a specific one.
2. Write your rules or use **Add block**, and save. Claude Code will read them in the next session.
3. To reuse some rules, select them and choose **Add block > Create block from selection**.
4. For rules that only apply to some files, click **New rule** and say which ones, for example `*.rs`. Claude reads them when it opens or changes one of those files with its tools.
5. **Context** shows what takes up the most in every session. Click an item to go to it.

### Cleanup and testing

- **Tools > Cleanup** suggests what to disable, with the ones you do not use already ticked. With fewer than 60 days of logs, it looks at the period they cover; with less than a week, it suggests none for lack of use. It deletes nothing: to get one back, filter by **Disabled** and enable it.
- **Tools > Test which skill is triggered** sends Claude your request and the name and description of your enabled skills.

### Backup

1. Choose **File > Back up my skills**. It includes your skills, subagents, favorites, tags, which skills are disabled, your blocks for `CLAUDE.md`, the language, the theme and the list order. It does not include versions or history.
2. To recover it, choose **File > Restore a backup**. You will see what is missing and what has changed, and choose what to restore.
3. If a project is no longer where it was, choose its folder.

### Settings

| Setting | Default |
|---|---|
| Language | Spanish if Windows is in Spanish; English otherwise |
| Theme | Light |
| Projects | None |
| List order | By name |
| Claude Code folder | `~/.claude`, or the one in `CLAUDE_CONFIG_DIR` |
| Data folder | `%LOCALAPPDATA%\SkillDeck`, or `data` beside the `.exe` in the portable version |

To try it without touching your skills, use other folders:

```powershell
SkillDeck.exe --claude-dir C:\test\claude --data-dir C:\test\data
```

### Limitations

- Backups are never deleted automatically.
- The figures in **Context** are approximate. `/context` in Claude Code gives the exact one.
- **Test which skill is triggered** is a prediction: in a real session Claude may choose another.
- Skills from claude.ai are not restored from a backup, because Claude Code downloads them.
- **Restore a backup** supports up to 500 MB uncompressed.
- The portable version does not create shortcuts and does not share settings, tags or history with the installed one.
- The portable version carries SkillDeck's data, not your skills: it shows the ones on the computer where you open it. The project list, project tags and favorites, and all history depend on paths, so they may not match on another computer. Tags and favorites of your personal skills are kept.

### Common problems

| Problem | Solution |
|---|---|
| "No usage data" appears | There are no Claude Code logs, or SkillDeck does not understand their format |
| Old uses do not match Claude Code | Claude Code deletes its logs after 30 days unless you change it; SkillDeck keeps the count of what it already read |
| The built-in skills are missing | Check that Claude Code is installed and press `F5` |
| The backup is larger than 500 MB | Unzip it and copy `personal\.claude` to `~/.claude` and each folder in `projects` to its project |

### Documentation

- [Full documentation](DOCUMENTATION.en.md)
- [Changelog](CHANGELOG.md)

## 🤝 Contributing 🤝

Suggestions and bug reports are welcome in [Issues](https://github.com/FranciscoFdez05/SkillDeck/issues). Before submitting a change, run the same checks as the CI:

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The tests use temporary folders and never touch your skills.

To publish a version, change the number in `Cargo.toml`, add its section to `CHANGELOG.md` and push the `vX.Y.Z` tag. The CI builds the files and creates a draft release, which is reviewed and published by hand. The full steps are in the [documentation](DOCUMENTATION.en.md#publishing-a-version).

## 📜 License

[MIT](LICENSE). The notices of the bundled components are in [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) and in **Help > Licenses**.

---

<p align="center">Developed with ❤ by <a href="https://github.com/FranciscoFdez05">Francisco</a></p>
