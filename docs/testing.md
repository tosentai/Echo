# Echo 1.0.0 release checks

Windows x64, 29 December 2026. These checks cover the local Windows build. The GitHub Actions build runs its own test suite.

## Executed

- The production frontend passed TypeScript checking and Vite bundling. The npm lock was checked with a clean-install dry run. Packages came from local caches.
- Twelve release-mode Rust tests passed. They cover the Win + V state machine and registration lifecycle, PNG and DIB handling, category rules, privacy rules, encrypted database reopen, duplicate merging, favorites, deletion, Ukrainian substring search, queue advancement and search timings.
- Six Node tests passed. They cover Unicode text, Base64, JSON, removing tracking parameters, queue reordering, snippet substitution, password-protected backup round trips, wrong passwords and tamper rejection.
- Windows accepted AddClipboardFormatListener. RegisterHotKey returned access denied in this restricted session even for Ctrl + Shift + V. The low-level hook installed on request and changed back to off. The Ctrl + Alt + V fallback registered both with and without Win + V replacement. Three simulated V taps with autorepeat and one WM_HOTKEY test message produced four queue actions in the native Windows message loop. Queue tests cover repeats, reverse order, retained items on failure and restoring held modifiers. These tests did not send real keyboard input to a third-party program. The real Win + V chord was not verified. The test did not have an active target window at the key step. Do not infer that the Windows panel was suppressed.
- With collection active, simulated Ctrl + V events in the native Windows loop delivered one, two and three in sequence. After the last item, ordinary Ctrl + V passed through. The WebView2 test verified activation, emptying, refilling and stopping collection. Physical Ctrl + V in another app still needs a hands-on test.
- In an earlier development build, both main and quick WebViews dispatched a request before managed state was registered. In 1.0.0, window creation is deferred until the store and listener are registered. A regression test checks every configured window. The WebView2 test counted unhandled promise rejections from the main document's initialization and checked for a startup toast. Neither occurred.
- A dedicated Tauri build opened the actual WebView2 windows with a temporary database and capture disabled. The native smoke test exercised onboarding, data import, English/light and Ukrainian/dark rendering, FTS queries, queue changes, deletion and undo. The light primary color and monochrome dark palette passed computed-style assertions. The README screenshots use sample data from this test. Production excludes QA commands and sample data.
- The setup test checks the embedded application and uninstaller by extracting to a new test directory and comparing SHA-256 digests. This does not perform a real installation.

## Measurements

Native FTS test, 10,000 synthetic short text clips in memory. Index build 531 ms. Each query ran 40 times. Measurements cover the query returning up to 100 IDs, excluding UI rendering, DPAPI load and keystroke handling.

| Query | Median | p95 |
| --- | ---: | ---: |
| проєкт 972 | 1.79 ms | 1.94 ms |
| example | 9.81 ms | 11.51 ms |
| type:text clipboard 9987 | 3.25 ms | 3.77 ms |

Quick Panel command through confirmed WebView window visibility took 46.3, 46.8, 46.8, 48.0, 48.6 and 44.8 ms in a running test instance with nine clips. This measures the command and visibility query, not physical keyboard latency or completed paint. The sampled native process working set was about 32 MiB. WebView2 subprocesses were excluded. Cold launch and total memory have not been benchmarked.

## Reproducing the desktop checks

Build the frontend first. Run the following from the project root in PowerShell.

```powershell
cargo test --release --locked --manifest-path src-tauri/Cargo.toml -- --nocapture
cargo run --release --locked --features qa --manifest-path src-tauri/Cargo.toml -- --self-test
```

The QA feature uses a temporary database. Wait for qa-result.txt, then quit through the tray. Build without the feature for distribution. The package script refuses QA binaries.

The live clipboard test is opt-in. It was skipped to leave the occupied system clipboard untouched. Use a disposable Windows session with an empty clipboard. This test writes several formats to the real clipboard and clears the test material.

```powershell
cargo test --release --locked --manifest-path src-tauri/Cargo.toml native_clipboard_round_trip -- --ignored --test-threads=1
```

## Additional manual checks

1. Test in a normal, unrestricted desktop session on both Windows 10 and 11. Install, update, test startup and verify both uninstall choices. Confirm that only the requested shortcuts are created and the Run entry is removed.
2. Check Ctrl + Shift + V with replacement off. Enable Win + V. In Notepad, press and hold Win + V, release the keys in both orders and confirm that exactly one Echo panel appears. Test Win + E and Ctrl + C/X/V. Disable the option, exit, simulate a crash on a test PC and uninstall. Confirm the previous Windows behavior after each.
3. Paste a Unicode string, a link, styled text, code, an Explorer file list and an image into suitable targets in Notepad, a browser and VS Code. Verify focus transfer, elevated-window fallback, missing file handling and that Echo does not capture its own writes.
4. Start sequential collection, copy A, B and C, then hold Ctrl and tap V three times in Notepad. Expect ABC. Confirm ordinary paste on the fourth tap and after stopping collection. Repeat in reverse mode and expect CBA. Exercise duplicate queue entries, sequential and reverse paste, manual selection, skip, return, reorder and paste all. Check the no-focus HUD on each monitor.
5. Test mixed DPI, negative monitor coordinates, sleep, hibernation, Explorer restart, disk limits, large histories and shortcut conflicts.
6. Check exclusion flags, incognito, password managers, custom exclusions, encrypted import through the native chooser, keyboard-only navigation, high contrast, screen readers and reduced motion. Audit the process and WebView runtime for network activity.

