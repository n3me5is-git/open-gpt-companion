# Architecture

Open GPT Companion hosts ChatGPT Web in a Windows desktop shell. This document defines the integration contract and acceptance targets. Use the [Windows checklist](testing.md) to establish which behaviors work on a particular build.

## Window and command boundaries

| Label | Surface | Tab collection |
| --- | --- | --- |
| `main` | Main window | Main only |
| `first` | Companion Main | Shared companions |
| `second` | Companion Twice | Shared companions |

Each Tauri 2 window hosts a local Svelte 5 and TypeScript toolbar in the top 44 logical pixels. Rust sizes the child WebView2 surface below it, accounting for DPI changes. Opening settings hides that surface so it cannot cover local controls. Only trusted local UI may dispatch native commands. Keep remote content outside privileged Tauri capabilities.

The toolbar calls `invoke('dispatch', {action, data})` with an object even when empty. The caller window determines the source. A `refresh` event invalidates cached state. Request `state` again for that window. Ignore stale responses after a newer selection.

| Action | Data |
| --- | --- |
| state, new, temp, previous, next | {} |
| select, close | {id} |
| move, copy | {target} with a window label |
| pin, hide, maximize, reload | {} |
| settings | {open} with a boolean |
| save | {settings} with the complete configuration |
| cache, cookies, codex, reference, delete | {} |
| main, first, second, quit | {} |

A successful dispatch returns `{win, tabs, active, settings}`. Each tab has string fields `id`, `title`, `account` and boolean flags `temporary`, `saved`. Use stable IDs across reordering. Closing a tab and deleting a remote conversation are separate actions.

The Rust entry points are `crate::run(app, win, action, data)` and `crate::settings(app)`. Snapshot the required state and release locks before calling either, changing native windows or emitting events. Never wait for a UI callback while holding the state lock.

## Session ownership

- Keep at least one tab per collection. A lone tab can omit its label. Keep + visible.
- Each companion remembers its selection and monitor position. If the second needs a distinct tab and only one exists, create a chat using the configured default. Temporary mode defaults off.
- Selecting a temporary tab already visible in the other companion swaps selections. Saved chats may offer independent views by preference. Two views loaded from a saved URL can have different drafts.
- Move the live controller without navigation when preserving a draft or temporary conversation. On failure retain the source. For a saved copy, open the saved URL in the same profile.
- Experimental temporary copy requires one live session with two interactive, independently sized layouts. Test this before enabling Copy. A scaled bitmap cannot satisfy the requirement. If the experiment fails, expose Move only for temporary chats. Closing a companion tab removes it from both companions. Closing one copy must preserve the other group.
- Keep one WebView2 profile per account. A profile owns authentication across its tabs. See [privacy](privacy.md).

## Native behavior

Route tray, single-instance launches and global shortcuts through the same window actions. Start with Windows is opt-in and starts hidden. Single activation toggles Companion Main and double activation toggles Companion Twice. Support a main-window preference. Validate pinned taskbar behavior separately because Windows handles activation of an existing taskbar window. Jump List tasks provide explicit targets.

Default Alt+Space toggles the first companion. A second Space press while Alt remains held selects the second instead. Suppress key repeat and avoid flashing the first. Restore a background unpinned window before hiding it on a later toggle. Pins default on independently. Hold Alt (Option on macOS) and tap the configured key twice for a new tab. Windows uses WebView2 accelerator events. WebKit cancels a per-view navigation request and validates the focused tab before dispatch. No timer starts on activation. Keep shortcut labels and remapping in settings.

App language (English or Italian) is independent of the requested web locale (default en-US). The website may override browser language. Settings also hold theme, account list and selection, startup, click preference, optional CSS and JS, global hotkey and local shortcut map.

For a saved conversation, encode its private URL in an unsent Codex draft. Check direct ChatGPT opening separately. A web conversation ID does not establish a Codex thread ID. See [integration tests](testing.md).
