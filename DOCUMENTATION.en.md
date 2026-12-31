# SkillDeck documentation

[Español](DOCUMENTACION.md) · [README](README.en.md) · [Changelog](CHANGELOG.md)

How SkillDeck 1.1.0 works inside: architecture, data formats, building, testing and publishing. To install and use it, start with the [README](README.en.md).

- [Architecture](#architecture)
- [Startup and configuration](#startup-and-configuration)
- [How each part works](#how-each-part-works)
- [Use of Claude Code](#use-of-claude-code)
- [Updates](#updates)
- [Stored data](#stored-data)
- [Building](#building)
- [Tests](#tests)
- [Publishing a version](#publishing-a-version)

## Architecture

SkillDeck is a single Windows executable written in Rust, with an [egui](https://github.com/emilk/egui) interface (`eframe`, drawn with OpenGL). The code has two layers:

- `core`: the logic, with no interface. It always receives its folders as parameters.
- `ui`: the interface. Views and dialogs only draw and return the chosen action; `ui/app` carries it out.

### Folders

| Path | Contents |
|---|---|
| `src/main.rs` | Opens the window |
| `src/cli.rs` | Arguments and startup folders |
| `src/core/skill/` | What a skill is: header, names, precedence, review and templates |
| `src/core/claude/` | What is read from and written to the Claude Code configuration |
| `src/core/storage/` | Files, backups, settings, tags and favorites |
| `src/core/workspace/` | User actions, which combine all of the above |
| `src/core/package/` | Skills in `.zip` files, with their checks |
| `src/core/cleanup.rs`, `diff.rs`, `update.rs` | Cleanup, differences between texts and checking for and installing new versions |
| `src/ui/app/` | Application state and the actions of each screen |
| `src/ui/views/` | Screens: list, editor and "Set up Claude" |
| `src/ui/dialogs/` | Modal windows |
| `src/ui/components/` | Controls, icons, Markdown and the diff view |
| `src/ui/i18n/` | Texts in Spanish and English. If one is missing, it does not compile |
| `src/ui/theme/` | Colors and fonts |
| `tests/` | Integration and interface tests |
| `installer/` | Inno Setup installer |
| `scripts/` | Packaging, release notes and third-party licenses |
| `assets/` | Logo, icon and screenshots |

## Startup and configuration

### Arguments and variables

| Option | Effect | Default |
|---|---|---|
| `--claude-dir <folder>` | Claude Code folder | `CLAUDE_CONFIG_DIR` or, if not set, `~/.claude` |
| `--data-dir <folder>` | SkillDeck data folder | `%LOCALAPPDATA%\SkillDeck`, or `data` beside the `.exe` in the portable version |

Arguments take precedence over variables. The portable version is the same program built with Cargo's `portable` feature.

### SkillDeck settings

They are stored in `config.json`, inside the data folder:

| Field | Values | Default |
|---|---|---|
| `language` | `spanish`, `english` | `english` if Windows is in a language other than Spanish; `spanish` otherwise |
| `theme` | `light`, `dark` | `light` |
| `sortOrder` | `name`, `newest`, `mostUsed`, `mostTokens` | `name` |
| `projects` | List of root folders | Empty |
| `marks` | Favorite and tags of each skill, by identifier | Empty |
| `blocks` | Your own blocks, with `title` and `text` | Empty |

The identifier of a skill is `origin|type|key`, for example `personal|skill|changelog`. For project skills, the origin includes the path. A tag can have up to 30 characters. If `config.json` is damaged, it is set aside as `config.json.bad` and the defaults are used.

### Claude Code settings

**Set up Claude > Settings** changes the personal `settings.json`:

| Setting | Field | Default |
|---|---|---|
| Let Claude save notes on its own | `autoMemoryEnabled` | On |
| Answer language | `language` | Not set |
| Style | `outputStyle` | Not set |
| Effort | `effortLevel` | Not set |
| Sign commits and pull requests as Claude | `attribution` | On |

A project's own settings take precedence, and changes apply from the next session.

## How each part works

### Finding skills

| Origin | Where it looks | Can be changed |
|---|---|---|
| Personal | `~/.claude/skills/*/SKILL.md` and `~/.claude/commands/**/*.md` | Yes |
| Project | The same folders inside `<project>/.claude` | Yes |
| claude.ai | `~/.claude/skills/synced/<account>/*` | No |
| Plugin | The folders listed in `plugins/installed_plugins.json`, and `plugins/synced` | No |
| Built-in | Claude Code is asked for the list | No |

The list is read again when you press `F5` and when you return to the window. The built-in ones, only when the app opens and with `F5`.

A skill that is a link to another folder can be edited, but not moved, renamed or deleted.

### Repeated names

1. A skill takes precedence over a command.
2. Between two of the same type, the personal one takes precedence over the project one.
3. At the same level, the Claude Code documentation does not define it, and SkillDeck says so.

Plugin and claude.ai skills have a prefix and do not conflict. If an enabled personal skill has the same name as a built-in one, the built-in one is no longer shown.

### Enabling and disabling

`"off"` is written to the `skillOverrides` object, under the key of the skill:

- Personal: in `~/.claude/settings.json`.
- Project: in `<project>/.claude/settings.local.json`.

The change is made on the text of the file, without reformatting the rest. If the JSON is not valid, it is left alone.

### Names

1 to 64 characters: unaccented lowercase letters, numbers and hyphens, with no hyphen at the start or end. Windows device names (`con`, `nul`, `com1`...) are not allowed, nor are `ship`, `ship-local`, `steward`, `synced` and `anthropic-skills`, which Claude Code uses.

### Editor

- Changing a field only modifies its lines. Unknown fields are kept.
- The line endings of the original file are respected.
- If the file has changed on disk since it was opened, it asks before replacing it.
- Templates for new skills: blank, task I launch myself, rules or reference, and separate research.

### Automatic review

| Level | What it detects |
|---|---|
| Error | Invalid YAML header |
| Warning | The description is missing or has fewer than 6 words |
| Warning | The description and `when_to_use` add up to more than 1536 characters |
| Warning | More than 500 lines |
| Warning | Mentioned files that do not exist |
| Warning | Invalid values in `effort`, `context`, `shell` and yes-or-no fields |
| Warning | Permission for any command in `allowed-tools`, such as `Bash` or `Bash(*)` |
| Warning | Claude can launch it on its own and it publishes, deploys or deletes something, such as `git push` |
| Tip | The description does not say when to use it |
| Tip | Fields Claude Code does not know |

### Importing and exporting

A file is read whole into memory and checked before anything is written. What you are shown is what is imported.

| Limit | One skill | Full backup |
|---|---|---|
| Size | 50 MB | 500 MB |
| Files | 1,000 | 20,000 |
| Folder depth | 12 | 40 |
| Path length | 180 characters | 400 characters |

The whole `.zip` is rejected if it is encrypted, or has links, repeated paths, or paths that would leave their folder or that Windows does not allow. The `.zip` must contain a single skill; anything outside its folder is shown and not imported.

Before importing, it flags commands that run when the skill loads (`` !`command` `` and ` ```! ` blocks), hooks, plugin files, permissions, unreadable headers, scripts and programs.

Exporting leaves out the folder's Git history. A command is exported as a skill. A skill with internal links cannot be exported.

### Usage and tokens

They come from the `.jsonl` logs in `~/.claude/projects`. Their format is not documented: if a use cannot be understood, "No usage data" is shown instead of an approximate figure.

Tokens are those of every reply Claude Code attributes to the skill (`attributionSkill`), from when it is triggered until your next message. The total adds new text, text read again from the cache and what Claude writes. Subagents are not included.

What has been read is stored in `usage.json`, so the count is kept when Claude Code deletes its logs.

### Cleanup

| Reason | Criterion |
|---|---|
| Not used | No uses in 60 days, or since the first log if there are fewer. With less than 7 days of logs, none are suggested. Skills created or changed in that period do not count |
| With errors | Invalid header, missing description, missing files or invalid values |
| Repeated name | Another one is used instead, or it is not known which of the two |
| High cost | One million tokens or more on average per use |

Only enabled skills that can be changed are listed. If two share the same key, they cannot be disabled here, because it would affect both.

### Instructions, rules and memory

- You can edit `CLAUDE.md`, `CLAUDE.local.md`, `.claude/CLAUDE.md` and the files in `rules/`.
- It warns you if a `CLAUDE.md` is over 200 lines, or if `MEMORY.md` is over 200 lines or 25 KB, which is what Claude Code reads at the start.
- A rule with `paths` in its header is only read with those files. Patterns go one per line or separated by commas.
- Deleting a memory note also removes its entry from `MEMORY.md`.

### Subagents

They are read from `agents/`, including subfolders. Claude Code silently skips the ones with an invalid header, or without a valid `name` or a `description`. SkillDeck points this out, and also flags repeated names, unknown fields, invalid values, missing instructions and `permissionMode: bypassPermissions`.

### Permissions

You can edit the `deny`, `ask` and `allow` lists in `permissions`. Claude Code checks them in that order and the first match wins.

| File | Reach |
|---|---|
| `~/.claude/settings.json` | For you, in every project |
| `<project>/.claude/settings.json` | For everyone who uses the project |
| `<project>/.claude/settings.local.json` | Only for you, in that project |

It flags rules that do not work, such as `Write(src/**)`, and rules that allow too much: any command, programs that can run something else (`python *`), commands that publish or delete, and all files.

### Context

It estimates what Claude reads at the start: the `CLAUDE.md` files with the files they import (up to 4 levels), the rules that are always read, the beginning of `MEMORY.md`, and the name and description of skills and subagents. It assumes about 3.5 characters per token. Claude Code's own text and MCP servers are not counted.

## Use of Claude Code

SkillDeck looks for `claude.exe` or `claude.cmd` in the `PATH` and in `~/.local/bin`. It runs it with no window, with a time limit and in the `claude` folder of its data, where there is no project. It never asks for or reads keys.

| Action | What it sends | Uses quota | Limit |
|---|---|---|---|
| List of built-in skills | The initial handshake, without calling the model | No | 60 s |
| **Improve with AI** | The text of `SKILL.md`, your directions and the review warnings | Yes | 5 min |
| **Test which skill is triggered** | Your request and the name and description of the enabled skills | Yes | 5 min |
| Install a plugin | `claude plugin install <id> --scope user` | No | 5 min |

The first three use `--safe-mode`, so no hooks or MCP servers are run. **Improve with AI** and **Test which skill is triggered** also turn off the tools, so Claude only receives and returns text. Canceling closes the process and any others it opened.

## Updates

The only connection SkillDeck makes itself is **Check for updates**: it asks for the latest release page on GitHub with the `curl.exe` that comes with Windows. It does so when you click it or, if you turn on **Settings > Updates**, also on opening. It downloads nothing without asking.

**Update now** downloads the file for the same architecture and checks that it matches `SHA256SUMS`. This detects damaged downloads, but it does not replace a signature: both files come from the same release.

| Version | How it updates |
|---|---|
| Installed | It runs the installer with `/SILENT /relaunch=1`. `/relaunch=1` is specific to `installer/SkillDeck.iss` and opens SkillDeck again |
| Portable | It renames the open `.exe` to `.exe.old`, puts the new one in its place and opens it. The `.old` file is deleted afterwards |
| Built from source | It does not update itself: it takes you to the download page |

SkillDeck counts as installed if `unins000.exe` is beside it. The names of the release files and `SHA256SUMS` must not change, because versions already installed look for them.

## Stored data

| Path in the data folder | Contents |
|---|---|
| `config.json` | Settings, tags, favorites and blocks |
| `usage.json` | Uses and tokens read from the logs |
| `backups/` | History and versions |
| `updates/` | Download of a new version. Deleted when SkillDeck opens again |
| `claude/` | Empty folder where Claude Code is run |

### History and versions

Each path has its own folder in `backups/<name>-<hash>/`, with one copy per change:

```text
backups/changelog-0123456789abcdef/
├── 20261229-120000-000/
│   ├── backup.json
│   └── content/changelog/SKILL.md
└── previous.json
```

- `backup.json` has `source`, `reason`, `createdAt` and, in versions saved by hand, `label` with the number and the note.
- `reason` is `edit`, `rename`, `move`, `delete`, `replace`, `restore`, `settings` or `version`.
- `previous.json` only exists if the skill was renamed or moved, and joins the two histories.

Restoring recovers the files in the copy and leaves the ones added later. Backups are never deleted automatically.

### Backup of all skills

**Back up my skills** creates a `.zip` with this structure:

```text
skilldeck.json
personal/.claude/...
projects/<project>/.claude/...
claude.ai/...
```

`skilldeck.json` stores the language, the theme, the list order, the path of each project, the blocks, and the tags, favorites and disabled skills. The `.claude` folders keep their structure, so they can also be copied by hand.

When restoring, anything that already exists and is different goes to the Recycle Bin and to the history. Tags, favorites and blocks are added to the ones you already have. The skills in `claude.ai/` are the ones you uploaded and are not restored: Claude Code downloads them.

### Safe writing

Files are written to a temporary file in the same folder and then renamed, so they are never left half-written.

## Building

You need Rust 1.95 or later and the Visual Studio C++ tools.

| Command | Result |
|---|---|
| `cargo run` | Builds and opens the development version |
| `cargo build --release` | `target\release\SkillDeck.exe` |
| `cargo build --release --features portable` | The same executable, which stores its data beside it |

The executable does not depend on the Visual C++ libraries: `.cargo/config.toml` includes them. `build.rs` adds the icon and product details.

### Installers and portable files

With Inno Setup 6 and the other Rust architectures installed:

```powershell
rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc
powershell -ExecutionPolicy Bypass -File scripts\package.ps1
```

It leaves one installer and one portable file per architecture in `target\dist`, plus `SHA256SUMS`. For a single architecture, add `-Arch x64`, `-Arch x86` or `-Arch arm64`.

The installer asks for no administrator rights, installs to `%LOCALAPPDATA%\Programs\SkillDeck` and never touches `%LOCALAPPDATA%\SkillDeck`, where the data is.

### Third-party licenses

When dependencies change, regenerate the notices with [cargo-about](https://github.com/EmbarkStudios/cargo-about):

```powershell
cargo about generate --locked -c scripts/licenses/about.toml scripts/licenses/about.hbs -o THIRD-PARTY-NOTICES.txt
```

It fails if it finds a license that is not accepted in `about.toml`.

## Tests

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

| File | What it tests |
|---|---|
| `src/**` | Unit tests, next to each module |
| `tests/workspace.rs` | Changes to skills, history and backups |
| `tests/interface.rs` | The real interface, without a window |
| `tests/claude_config.rs` | Claude Code configuration |
| `tests/assistant.rs` | Requests to a simulated `claude` |
| `tests/usage.rs`, `tests/notes.rs` | Usage, tokens and memory |

They all use temporary folders. Some do not run by default:

| Command | What it does |
|---|---|
| `cargo test --test interface renders -- --ignored` | Creates images of the interface in `target/ui`. Needs a graphics card |
| `cargo test --test interface realTrash -- --ignored` | Uses the Windows Recycle Bin and then removes what it leaves |
| `cargo test --lib realGitHub -- --ignored` | Contacts GitHub and downloads the latest version, without installing it |
| `cargo test --test assistant realClaudeListsItsBuiltins -- --ignored` | Asks the installed Claude Code for the list |
| `cargo test --test assistant realClaudeImprovesASample -- --ignored` | Improves a sample skill. **Uses your account's quota** |

## Publishing a version

The `.github/workflows/ci.yml` workflow works like this:

| When | What it does |
|---|---|
| Pull request to `main` | Runs the tests |
| Push to `main` | Runs the tests and creates the installers and portable files |
| `v*` tag | All of the above and, if everything passes, creates the draft release |

Steps:

1. Change `version` in `Cargo.toml` and run `cargo build` to update `Cargo.lock`.
2. Add the `## X.Y.Z - YYYY-MM-DD` section to `CHANGELOG.md`. The release notes come from there, followed by `scripts/release-install.md`.
3. Update the version in the badge and in the `Get-FileHash` example of both READMEs, and retake the screenshots if the interface has changed.
4. Bring the changes to `main` and wait for the CI to pass.
5. Create the tag and push it:

   ```powershell
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```

6. Review the draft on GitHub and publish it. It must have six executables and `SHA256SUMS`.

The CI stops if the tag does not match `Cargo.toml` or if a file is missing.
