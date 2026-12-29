<div align="center">

[Español](README.md) · **English**

<img src="assets/logo.png" alt="SkillDeck logo" width="128">

# SkillDeck

![Rust](https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4)
[![MIT](https://img.shields.io/badge/License-MIT-4A3ED6)](LICENSE)

</div>

A desktop app to view, create, organize and improve your Claude Code skills. It shows the list on one side and the properties and contents on the other. Install it on Windows or use the portable version, with no server, no accounts of its own and no telemetry. It works offline, except for what uses Claude, installing plugins and checking for updates.

> [!NOTE]
> SkillDeck is an independent project. It is not an official Anthropic product, nor is it endorsed by Anthropic.

![SkillDeck window](assets/screenshot-en.png)

## ✨ Features ✨

- **Everything in one place:** personal, project, plugin and claude.ai synced skills, the ones that come inside Claude Code (`/init`, `/code-review`...) and legacy commands. Plugin, claude.ai and Claude Code skills are read-only.
- **Your skills and Claude's, kept apart:** choose **My skills** or **Built into Claude** above the list and, within each group, show only your favorites.
- **Search and filters** by name, description, origin, state and tags.
- **Tags and favorites:** give each skill any tags you like and mark your favorites to see them first. They are stored in SkillDeck and never touch the skills.
- **Repeated names:** warns you and explains which one Claude Code uses.
- **Add skills:** write or paste the text, or upload a `.md`, a `.txt` or a `.zip` with the whole folder. SkillDeck adds any missing header and suggests a description. If the skill already exists, it asks before replacing it.
- **Full management:** create, edit, replace the contents, duplicate, rename, copy, move and delete. Deleted skills go to the Recycle Bin.
- **Usage:** how many times each skill was used and when, from the local Claude Code logs. If it cannot understand them, it shows "No usage data".
- **Tokens:** how many each skill has spent in total and on average per use, using the figures Claude Code records. Click the total in the details to see the breakdown. Subagents are not included.
- **Set up Claude Code:** edit your `CLAUDE.md` files (how it should work, write classes, comment...) with example blocks or your own, create rules that are only read with certain files, fix or delete memory notes, manage plugins and change the most useful settings. Everything is backed up first.
- **Subagents:** create and edit your personal and project ones, with warnings when Claude Code is not going to load them.
- **Permissions:** decide what Claude can do without asking, with warnings about dangerous rules and rules that do nothing.
- **Context:** estimates how many tokens Claude reads at the start of every session, so you know what to trim.
- **Claude memory:** pick a project and view its `CLAUDE.md` (the one `/init` creates) and the notes Claude saves on its own (the ones in `/memory`).
- **Cleanup:** gathers the enabled skills you have not used for 60 days, the ones with errors, the ones with repeated names and the most expensive ones, so you can disable them in one go.
- **Review before importing:** it shows every file and flags scripts, automatic commands and permissions. It runs nothing. It also exports your skills as `.zip`.
- **Enable and disable** without moving the skill, using the official `skillOverrides` setting.
- **Editor with preview**, a field form and templates. It only changes what you touch and keeps fields it does not know.
- **Automatic review:** invalid frontmatter, vague or long descriptions, missing files and risky actions Claude could launch on its own.
- **Improve with AI:** Claude suggests changes and you choose which ones to apply.
- **Test which skill is triggered:** write a request and Claude says which one it would use and why, without running anything.
- **Versions:** save a skill as v1, v2..., with a note, and compare or go back to any of them.
- **History:** a backup before every change, with comparison and restore.
- **Back up all your skills** to a single `.zip`, without the ones from Claude or plugins, and restore them from the app itself.
- **Spanish and English**, with light and dark themes.

## 🖥 Requirements

- Windows 10 or 11 (x64, ARM64 or x86), with OpenGL 2.0 or later.
- To see the skills built into Claude Code: Claude Code installed. SkillDeck opens it for a moment, with no window, to ask for the list; it uses no quota.
- Only for **Improve with AI** and **Test which skill is triggered**: Claude Code installed and signed in, plus an internet connection.
- To install plugins: Claude Code installed and an internet connection.
- To build it: [Rust](https://rustup.rs) 1.95 or later and the Visual Studio C++ tools.

## 📦 Installation guide ⚙

Download the file for your computer from [Releases](https://github.com/FranciscoFdez05/SkillDeck/releases/latest). If in doubt, choose the x64 installer.

| Computer | Installer | Portable |
|---|---|---|
| 64-bit Intel or AMD (most common) | `win-x64-setup` | `win-x64-portable` |
| 64-bit ARM (Snapdragon) | `win-arm64-setup` | `win-arm64-portable` |
| 32-bit Intel or AMD | `win-x86-setup` | `win-x86-portable` |

- **Installer**, recommended. It installs for your user, without administrator rights, and appears in the Start menu. To update, run the new installer: it keeps your settings, tags, favorites and history. Uninstalling does not delete them either.
- **Portable:** a single `.exe` that works without installing anything. Put it in a folder you can write to and open it. It keeps everything in the `data` folder beside it.

The executables are not signed, so Windows may show a SmartScreen warning: click **More info > Run anyway**. To check your download, compare the result of `Get-FileHash <file>` with the `SHA256SUMS` file.

Limitations of the portable version:

- It does not create shortcuts or update itself: to update, replace the `.exe` and keep the `data` folder.
- It does not share settings, tags or history with the installed version.
- It carries SkillDeck's data, not your skills: it shows the ones on the computer where you open it.
- The project list, project tags and favorites, and all history depend on paths. They may not match on another computer. Tags and favorites of your personal skills are kept.

If you would rather build it:

```powershell
git clone https://github.com/FranciscoFdez05/SkillDeck.git
cd SkillDeck
cargo build --release
```

The app is created at `target\release\SkillDeck.exe`. To create the installers and the portable files in `target\dist`, install [Inno Setup 6](https://jrsoftware.org/isinfo.php), add the other architectures with `rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc` and run:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package.ps1
```

## 📋 User guide 🕹

1. When you open it, you will see your personal skills from `~/.claude/skills`.
2. To see the skills of a project, go to **Settings > Add project** and choose its root folder.
3. Click **Add skill** to create one or upload a file. You can also drag it onto the window.
4. Click **Edit** to change a skill. With **Replace contents**, in the editor or the **Skill** menu, you can paste new text or upload a `.md`, a `.txt` or a `.zip`; the `.zip` replaces the whole folder. Use the **Skill** menu (or right-click) for all other actions.
5. If **Repeated name** appears, click it to see which one takes precedence.
6. In the editor, open **Review** to see the warnings, **Versions** to save the skill as it is and come back to it later, and **History** to compare or recover the automatic backups. **Back up my skills** does not include versions or history.
7. **Improve with AI** sends the text of `SKILL.md` to Claude through your Claude Code and uses your account's quota. It warns you before starting, never asks for or stores keys, and saves nothing until you click **Save**.
8. To share a skill, choose **Export** in the **Skill** menu. **Import** opens a file you received directly: review the warnings before confirming.
9. Click the star on a row to make it a favorite, and choose **Tags** in the **Skill** menu to classify it. Click a list header to sort by it.
10. To save all your skills, choose **File > Back up my skills**. It also includes your subagents, favorites, tags, which skills are disabled, your blocks for `CLAUDE.md`, the language, the theme and the list order.
11. To recover them, choose **File > Restore a backup**. You will see what is missing and what has changed, and choose what to restore. If a project is no longer where it was, choose its folder. Skills from claude.ai are not restored, because Claude Code downloads them. Backups of up to 500 MB uncompressed are supported; if yours is larger, unzip it and copy `personal\.claude` to `~/.claude` and each folder in `projects` to its project.
12. To disable what you do not need, choose **Tools > Cleanup**. The ones you do not use are already ticked. If there are fewer than 60 days of logs, it looks at the period they cover, and with less than a week it suggests none for lack of use. It deletes nothing. To get one back, filter by the **Disabled** state and enable it.
13. To tell Claude how to work, click **Set up Claude**. Under **Instructions**, choose **All projects** or a specific one, write your rules or use **Add block**, and save. Claude Code will read them in the next session. **History** brings back earlier backups.
14. To reuse your rules, select them and choose **Add block > Create block from selection**; they are stored in the SkillDeck settings. For rules that only apply to some files, click **New rule** and say which ones, for example `*.rs`. Claude reads them when it opens or changes one of those files with its tools.
15. To find out whether a description works, choose **Tools > Test which skill is triggered** and write a request. It sends Claude the request and the name and description of your enabled skills, and uses quota. It is a prediction: in a real session it may choose another.
16. To reduce what every session uses, open **Set up Claude > Context**. Click an item to go to it. The figures are approximate; `/context` in Claude Code gives the exact one.
17. To see whether there is a new version, choose **Help > Check for updates**. It only contacts GitHub at that moment.

| Shortcut | Action |
|---|---|
| `Ctrl+F` | Search |
| `Ctrl+N` | Add skill |
| `Ctrl+S` | Save in the editor |
| `F5` | Read the skills again |

Settings and backups are stored in `%LOCALAPPDATA%\SkillDeck`, or in `data` in the portable version. Backups are never deleted automatically. The usage and token counts are stored there too, because Claude Code deletes its logs after 30 days unless you change it.

To try it without touching your skills, use other folders:

```powershell
SkillDeck.exe --claude-dir C:\test\claude --data-dir C:\test\data
```

## 🤝 Contributing 🤝

Suggestions and bug reports are welcome in [Issues](https://github.com/FranciscoFdez05/SkillDeck/issues). Before submitting a change, run `cargo test`; the tests use temporary folders and never touch your skills.

## 📜 License

[MIT](LICENSE). The notices of the bundled components are in [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) and in **Help > Licenses**.

---

<div align="center">

Developed with ❤ by [Francisco](https://github.com/FranciscoFdez05)

</div>
