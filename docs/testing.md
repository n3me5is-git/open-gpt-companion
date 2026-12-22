# Testing Open GPT Companion

## Isolated profile and zoom regression

Run `node docs/tests/profile-isolation.cjs <path-to-Open-GPT-Companion-Portable.exe>` in a disposable Windows VM after npm ci. Close other instances first. The suite copies the portable executable to a unique temporary directory and enables loopback WebView2 debugging for that process only. It needs anonymous access to the ChatGPT site. Never sign in. It writes synthetic cookie and storage markers, checks per-profile clearing and tests independent page zoom. Discard the printed test directory after the run.

## Diagnostics

Recording is off in normal use. Demo mode and the diagnostics launch flag enable it for that process. The in-memory buffer holds at most 96 events. Only fixed event categories, window labels, relative times, duration and success status are recorded. Preview adds app version, recording and demo flags, hotkey registration status, window dimensions, scale, visibility, focus and tab counts. This can reveal patterns of activity such as a Google sign-in attempt.

The exporter builds the JSON on the Rust side and writes a local plaintext file only on request. There is no automatic upload of this report. Remove an exported file separately when finished. Do not confuse the diagnostics report with the web browser profile, system crash reports or the signed update manifest. Those have different contents and retention rules.

For sign-in problems, enable diagnostics before using a disposable test account. Events classify the navigation stage (provider, OpenAI, return, ChatGPT or other) and whether the client allowed it. Check for a refused navigation, an authentication popup, a denied response or a rate limit. A completed page load alone does not establish a successful sign-in. Never include a redirect URL, browser cookie, authentication code or real account screenshot in an issue.

Quit from the tray before starting another mode. Start the installed executable with `--demo` for a local test page with a random page identifier. Move a draft and compare its number and text across windows. Demo settings are temporary. Use `--diagnostics` to record startup on normal pages, or start recording in Settings → Advanced. Preview events before exporting. Export replaces the local diagnostics/latest.json file. Stopping clears memory only. No chat text, URLs, profile names or key values are recorded.

Use `--safe-mode` to bypass user CSS and JavaScript for this launch. Settings → Advanced can also disable both persistently. Reload affected tabs after saving drafts to remove existing script effects. Built-in theme and command handlers remain active. If Windows rejects the global shortcut, select the warning in the toolbar and choose another combination.

The Edge smoke test uses synthetic audio and video and a local file payload. Check real permission prompts separately in WebView2.

## Setup

Run from the repository root on x64 Windows with Node 22, npm, stable MSVC Rust, Visual Studio C++ build tools, Windows SDK and WebView2 Runtime. Use the committed npm lockfile. Keep test accounts out of Actions.

```powershell
npm ci
npm run check
npm test -- --passWithNoTests
npm run build
node --test docs/tests/package.checks.mjs
cargo test --manifest-path src-tauri/Cargo.toml -p open-gpt-companion --all-targets
npm run tauri build -- --bundles nsis
```

The standalone Node suite needs no dependencies. It creates temporary synthetic files under docs/tests, checks version selection, header rejection, allowlisted output, checksum formatting and cleanup, then removes its fixtures. It does not launch a browser or execute the fake installer. A Vitest run with zero discovered tests gives no UI coverage.

## Windows acceptance checklist

Record the build SHA, Windows version, WebView2 version, display scales, pass or fail and minimal reproduction. Mark untested cases explicitly. Use [privacy-safe fixtures](privacy.md).

| Scenario | Expected result |
| --- | --- |
| Clean install, upgrade, quit and relaunch | Single process owner, one tray icon, no orphaned global shortcut. Autostart off initially. Enable, sign in again and check tray-only startup. |
| Alt+Space, then held Alt with two Space taps | Single toggles first. Double toggles only second. Try key repeat, modifier release, slow taps and registration conflict. Remap and restart. |
| Tray and pinned taskbar | Check single and double separately, including startup, hidden and visible states. Check main preference, Jump List targets, reload and quit. Report OS activation differences. |
| Independent pinning | Unpin one, obscure it, invoke its hotkey twice. First restores focus, next hides. Check taskbar visibility and the other pin. |
| Two monitors at 100% and 150% | First placements avoid overlap where space permits. Reopen at remembered positions. Disconnect one monitor and verify reachability. Toolbar stays 44 logical pixels. |
| Shared tabs | With one temporary tab A open second, expect new B. Select A in second, expect first to show B. Hide and restore both. Close A, check both lists and independent main list. Close last, check replacement and +. |
| Move and copy | Move a temporary chat during streaming with a draft, scroll and attachment. Check no reload. Test saved copies for independent navigation. Check the [dual-view gate](#dual-view-gate). |
| Composer | Type nn and pp before and after refocusing. Check that they remain text. Hold Alt or Option and double-tap N, P or period as configured. Test release between taps, slow taps, repeat, disabled settings, drafts and both Companion positions. |
| Free size | Reset each Companion and switch its mode from either side to free. Expect 420 × 612 logical pixels by default or the configured free size within the work area. Check a hidden owner and a swap. |
| Settings | Open and dismiss over a live tab. Switch English and Italian independently from web language. Test both themes, temporary default, restart, CSS removal and script removal. |
| Accounts | Sign into two test profiles, including external login where supported. Switch tabs. Clear cache, then one profile's cookies. Confirm the other stays signed in. |
| Media and files | Grant, deny and revoke camera and microphone. Test file chooser, canceled transfer, download destination and interrupted connection. Check permission origin. |
| Official app | Try saved, unsaved and temporary chats. Verify saved private URL, cold and warm Codex startup, unsent draft and missing handler. Verify actual destination before claiming direct ChatGPT support. |
| Recovery | Go offline, reconnect and reload. Test renderer loss. Check settings remain reachable and failures do not silently delete live tabs. |

## Dual-view gate

Open the same temporary session in a wide main window and a narrow companion. Verify independent responsive layout during simultaneous resizing. Alternate typing, focus, selection, scrolling and file interaction while a reply streams. Check for duplicate requests, stale pixels and input offset. Close each side first in separate trials. The other group must retain the conversation. If this fails, require Move only for temporary chats and swaps between companions.

## Performance

Measure cold launch to usable composer and warm toggle to focused input over ten runs. Report median and worst latency. Record aggregate working set and CPU for the app and its WebView2 processes after 60 seconds idle with 1, 5 and 10 tabs. Compare visible and hidden windows, then repeat while streaming. Check memory after 30 open/close cycles. Compare against the previous build on the same machine.

### Unified Windows setup

- As a standard user and a split-token administrator, check the personal default, no UAC, HKCU and custom path reuse. Check Finish opens the main window unelevated and unchecking it leaves the app closed. Test tray startup separately.
- Cancel All users elevation and verify setup stays on the choice page. Approve with administrator credentials and check Program Files, HKLM, machine.install and shortcuts across accounts. Check personal and machine conflicts before upgrading.
- Update each scope with startup on and off. Verify paths and profiles survive, only machine updates request UAC, cancellation leaves the running app open and successful restart opens the main window. Check uninstall with and without profile removal.
- Verify exactly one setup EXE and one portable ZIP in checksum order. Recheck template compatibility with the bundled NSIS includes whenever Tauri CLI changes.
