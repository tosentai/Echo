<p align="center">
  <img src="docs/echo.svg" width="86" alt="">
</p>
<h1 align="center">Echo</h1>
<p align="center"><strong>Copy several things. Paste them in order.</strong></p>
<p align="center">A local clipboard manager for Windows 10 and 11 · x64</p>
<p align="center">
  <a href="https://github.com/tosentai/Echo/releases/download/v1.0.0/Echo-1.0.0-x64-Setup.exe"><strong>Download installer</strong></a> &nbsp;·&nbsp;
  <a href="https://github.com/tosentai/Echo/releases/download/v1.0.0/Echo-1.0.0-x64.exe">Portable EXE</a> &nbsp;·&nbsp;
  <a href="https://github.com/tosentai/Echo/releases/tag/v1.0.0">Release notes</a> &nbsp;·&nbsp;
  <a href="README.uk.md">Українською</a>
</p>

![Echo workspace showing clipboard history, collections and a color preview](docs/workspace.png)

Echo keeps a searchable history of text, links, code, images and file references on your PC. Bring up the Quick Panel in the app you're using, find a clip and press **Enter** to paste it. No account or network connection is required.

## Try the paste queue

Say you're filling out a form with a first name, last name and email address. Copy all three before you switch to the form.

1. Press **Ctrl + Alt + C** to start collecting. The default mode is **Sequential**.
2. Copy `Ada`, `Lovelace` and `ada@example.com` separately with **Ctrl + C**. Leave collection on.
3. Click the first field. Press **Ctrl + V**, **Tab**, **Ctrl + V**, **Tab**, **Ctrl + V**.

| First name | Last name | Email |
| --- | --- | --- |
| Ada | Lovelace | ada@example.com |

Each press takes one entry. The floating indicator shows what's next. When the queue runs out, **Ctrl + V** resumes normal paste. Press **Ctrl + Alt + C** again to stop collecting if the indicator is still on.

Open **Ctrl + Alt + Q** to reorder entries, reverse the sequence, skip an item or choose manually. **Ctrl + Alt + V** works with remaining entries after you stop collecting. The queue lasts until you exit Echo. Save it as a collection to keep it.

## Find an older clip

<p align="center">
  <img src="docs/quick-panel.png" width="696" alt="Quick Panel with search, clip types and a two-item paste queue">
</p>

Press **Ctrl + Shift + V** to open the Quick Panel. Start typing, use the arrow keys to select a result and press **Enter**. In the full workspace, Enter copies the selected clip instead.

| Search | What it finds |
| --- | --- |
| `app:chrome type:link github` | GitHub links copied from Chrome |
| `date:yesterday type:code` | Code copied yesterday |
| `folder:studio tag:design` | Clips tagged “design” in the Studio collection |
| `is:favorite` | Your starred clips |

- **Reuse text.** Pin frequent clips or create snippets with named fields and `[date]`, `[time]` or `[clipboard]`.
- **Clean up a clip.** Strip tracking parameters, format JSON, convert colors or check contrast.
- **Keep formatting.** Paste rich text where supported, or use **Shift + Enter** in the Quick Panel for plain text. File clips point to the original files.
- **Make it yours.** Choose English or Ukrainian, light or graphite dark mode, and custom shortcuts.

## Install and update

Download the [installer](https://github.com/tosentai/Echo/releases/download/v1.0.0/Echo-1.0.0-x64-Setup.exe) for per-user installation or [run the portable EXE](https://github.com/tosentai/Echo/releases/download/v1.0.0/Echo-1.0.0-x64.exe). Both use the same history on this PC. Echo requires WebView2. The installer also uses .NET Framework 4.8. The binaries are unsigned. You can compare their SHA-256 hashes with `SHA256SUMS.txt` on the [release page](https://github.com/tosentai/Echo/releases/tag/v1.0.0).

Complete the initial setup to start capture. Closing the main window keeps Echo in the tray by default. To update, choose **Exit** from the tray menu before running the new installer. Uninstalling through Windows lets you keep or erase local history.

### Use Win + V

In **Settings → Windows integration**, enable **Replace Windows Clipboard History**. If Windows still opens its own panel, turn this option off and use **Ctrl + Shift + V** or the tray menu. Echo leaves Windows history and sync settings unchanged.

<details>
<summary><strong>Default shortcuts and troubleshooting</strong></summary>

| Shortcut | Action |
| --- | --- |
| Ctrl + Shift + V | Open Quick Panel |
| Ctrl + Alt + E | Open the workspace |
| Ctrl + Alt + C | Start or stop queue collection |
| Ctrl + Alt + Q | Open the paste queue |
| Ctrl + V | Paste the next entry during automatic collection |
| Ctrl + Alt + V | Use the queue after collection stops |
| Ctrl + Alt + S | Skip the next entry |
| Ctrl + Alt + P | Pause or resume capture |
| Ctrl + Alt + I | Toggle incognito |
| Ctrl + K | Show clip actions |
| Esc | Close Quick Panel |

**Ctrl + V** behaves normally inside Echo, in manual mode, while paused or incognito, and when the queue is empty or collection is off. If another app uses a shortcut, change it in Settings. Windows may block pasting into elevated apps.

Echo uses Windows hotkey registration and a keyboard hook for supported combinations when needed. The hook does not store keystrokes. See the [Windows test notes](docs/testing.md) for coverage and limitations.

</details>

## Privacy and backups

History lives in `%LOCALAPPDATA%\app.tosentai.echo`. Echo encrypts clip payloads with Windows DPAPI for your user account and builds its search index in memory. Other programs running under that account may be able to decrypt records. Counts, hashes and approximate sizes can remain visible.

Echo filters known password managers and common secret patterns. Filters can miss sensitive content. **Pause capture before copying a secret.** Pausing and incognito leave existing history and the system clipboard intact.

Use **Settings → Import and export** to create a password-protected backup. Import merges records. A lost backup password cannot be recovered.

## Build from source

Echo uses Rust, Tauri 2, Windows SQLite, React and TypeScript. On Windows x64, install Node.js 24, stable Rust with MSVC, the Visual Studio C++ Build Tools, a Windows SDK with `winsqlite3.lib`, WebView2 and the .NET Framework compiler.

```powershell
git clone https://github.com/tosentai/Echo.git
cd Echo
npm.cmd ci
npm.cmd test
npm.cmd run build
cargo test --locked --release --manifest-path src-tauri/Cargo.toml
.\Build.cmd
```

The installer and portable executable are written to `release\`. See [testing](docs/testing.md) for the isolated WebView2 checks.

[MIT license](LICENSE) · [Font license](public/fonts/OFL.txt) · [Report an issue](https://github.com/tosentai/Echo/issues)
