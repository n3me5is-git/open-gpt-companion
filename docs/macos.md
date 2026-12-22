# Open GPT Companion on macOS

The macOS bundle targets macOS 14 (Sonoma) or later. Tauri merges
`tauri.macos.conf.json` with the shared configuration to produce an app
and a DMG using the existing 128 × 128 PNG.

## Optional side panel

Choose left or right docking for either Companion. To allow it to resize
another app, enable Open GPT Companion in System Settings → Privacy &
Security → Accessibility. Leave access disabled to keep using a floating
window. Companion checks existing trust only when docking is attempted.
The docking implementation does not request Automation permission. Confirmation dialogs use the system's osascript tool.

Focus a resizable window and invoke Companion with the shortcut. The
panel uses the display with the largest overlap with that window, leaving
the menu bar and Dock outside the work area. Panel width is 360–720
points, capped at 45% of the work area. If the other app rejects the
split, Companion attempts to undo the change before trying 360 points.

Hiding or quitting restores the original window by its retained
Accessibility reference, even if its title or focus changed. Moving or
resizing it yourself overrides restoration. Closed, minimized or
full-screen windows are left alone. There is no background watcher.
Restoration is best effort if an app stops responding, permission is
revoked, or Companion is forcibly terminated.

## Integration and profiles

Call `dock` off the main thread immediately before showing the hidden
`first` window. A false result means show it floating. Call `restore()`
on hide, failed show and normal exit, including during preparation.

WebKit chooses its own storage location. Pass the same stable account key
to all related webviews. SHA-256 over a versioned prefix, demo flag and
UTF-8 account key supplies the first 16 bytes for the store identifier.
Changing this mapping disconnects existing sessions. Removing a local
profile directory alone does not clear WebKit data. Account cleanup must
close associated webviews and remove the store using `store_id(account, demo)`.

## Verification on a Mac

1. Run the Rust tests in macOS CI. Check the app and DMG launch on Sonoma.
2. With Accessibility disabled, try both sides. Expect floating behavior,
   no permission prompt and no change to the focused window.
3. Grant access and try both sides with TextEdit on each display, including
   a display left of the primary. Check the shared edge and full work height.
4. Switch focus to a second document and hide Companion. Only the original
   document should return to its prior bounds. Repeat with normal quit.
5. Manually resize the paired document, then hide twice. Its new bounds
   should persist. Repeat with a closed document and a full-screen window.
6. Try an app with a large minimum width. Check for a compact split or
   rollback without a partially resized window.
7. Verify two accounts have separate cookies, each survives relaunch,
   and demo mode cannot reuse either live store.
