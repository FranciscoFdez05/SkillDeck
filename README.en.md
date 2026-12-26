<div align="center">

[Español](README.md) · **English**

<img src="assets/logo.png" alt="SkillDeck logo" width="128">

# SkillDeck

![Rust](https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4)
[![MIT](https://img.shields.io/badge/License-MIT-4A3ED6)](LICENSE)

</div>

A desktop app to view, create, organize and improve your Claude Code skills in a card gallery. It is a single `.exe` with no server, no accounts of its own and no telemetry. It works offline, except for AI improvement.

> [!NOTE]
> SkillDeck is an independent project. It is not an official Anthropic product, nor is it endorsed by Anthropic.

![SkillDeck gallery](assets/screenshot-en.png)

## ✨ Features ✨

- **Everything in one place:** personal, project, plugin and claude.ai synced skills, plus legacy commands. Plugin and claude.ai skills are read-only.
- **Search and filters** by name, description, origin, state and tags.
- **Tags and favorites:** give each skill any tags you like and mark your favorites to see them first. They are stored in SkillDeck and never touch the skills.
- **Repeated names:** warns you and explains which one Claude Code uses.
- **Add skills:** write or paste the text, or upload a `.md`, a `.txt` or a `.zip` with the whole folder. SkillDeck adds any missing header and suggests a description. If the skill already exists, it asks before replacing it.
- **Full management:** create, edit, duplicate, rename, copy, move and delete. Deleted skills go to the Recycle Bin.
- **Usage:** how many times each skill was used and when, from the local Claude Code logs. If it cannot understand them, it shows "No usage data".
- **Review before importing:** it shows every file and flags scripts, automatic commands and permissions. It runs nothing. It also exports your skills as `.zip`.
- **Enable and disable** without moving the skill, using the official `skillOverrides` setting.
- **Editor with preview**, a field form and templates. It only changes what you touch and keeps fields it does not know.
- **Automatic review:** invalid frontmatter, vague or long descriptions, missing files and risky actions Claude could launch on its own.
- **Improve with AI:** Claude suggests changes and you choose which ones to apply.
- **History:** a backup before every change, with comparison and restore.
- **Spanish and English**, with dark and light themes.

## 🖥 Requirements

- 64-bit Windows 10 or 11, with OpenGL 2.0 or later.
- Only for **Improve with AI**: Claude Code installed and signed in, plus an internet connection.
- To build it: [Rust](https://rustup.rs) 1.95 or later and the Visual Studio C++ tools.

## 📦 Installation guide ⚙

Download the `.exe` from [Releases](https://github.com/FranciscoFdez05/SkillDeck/releases) and open it. No installation needed.

If you would rather build it:

```powershell
git clone https://github.com/FranciscoFdez05/SkillDeck.git
cd SkillDeck
cargo build --release
```

The app is created at `target\release\SkillDeck.exe`.

## 📋 User guide 🕹

1. When you open it, you will see your personal skills from `~/.claude/skills`.
2. To see the skills of a project, go to **Settings > Add project** and choose its root folder.
3. Click **Add skill** to create one or upload a file. You can also drag it onto the window.
4. Click **Edit** to change a skill, or the three-dot button for all other actions.
5. If **Repeated name** appears, click it to see which one takes precedence.
6. In the editor, open **Review** to see the warnings and **History** to compare or recover an earlier version.
7. **Improve with AI** sends the text of `SKILL.md` to Claude through your Claude Code and uses your account's quota. It warns you before starting, never asks for or stores keys, and saves nothing until you click **Save**.
8. To share a skill, choose **Export** in the three-dot menu. **Import** opens a file you received directly: review the warnings before confirming.
9. Click the star on a card to make it a favorite, and choose **Tags** in its menu to classify it.

| Shortcut | Action |
|---|---|
| `Ctrl+F` | Search |
| `Ctrl+N` | Add skill |
| `Ctrl+S` | Save in the editor |
| `F5` | Read the skills again |

Settings and backups are stored in `%LOCALAPPDATA%\SkillDeck`. Backups are never deleted automatically. The usage count is stored there too, because Claude Code deletes its logs after 30 days unless you change it.

To try it without touching your skills, use other folders:

```powershell
SkillDeck.exe --claude-dir C:\test\claude --data-dir C:\test\data
```

## 🤝 Contributing 🤝

Suggestions and bug reports are welcome in [Issues](https://github.com/FranciscoFdez05/SkillDeck/issues). Before submitting a change, run `cargo test`; the tests use temporary folders and never touch your skills.

## 📜 License

[MIT](LICENSE)

The Schibsted Grotesk font is under the [OFL 1.1](assets/fonts/OFL.txt) license.

---

<div align="center">

Developed with ❤ by [Francisco](https://github.com/FranciscoFdez05)

</div>
