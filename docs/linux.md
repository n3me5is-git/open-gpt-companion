# Linux

The Linux bundle override selects Debian and AppImage packages, the existing PNG icons and the GTK application ID. Both use GTK and WebKitGTK. The X11 utilities below are optional host tools for docking, including when running the AppImage.

## Side panel

Enable docking and bring a resizable application to the foreground before opening the selected Companion. On an X11 desktop with an EWMH window manager, Companion uses the work area of the monitor containing the middle of that window. It reserves up to 45% of the width on the chosen side.

The session needs `wmctrl`, `xprop` and `xwininfo` on PATH. On Debian and Ubuntu the latter two come from `x11-utils`. Companion invokes these tools directly. It does not request automation permissions or force a display backend. Wayland sessions, including XWayland, use the floating window. Missing tools, unsupported windows and insufficient space also fall back to floating.

Companion checks the peer's PID, window type, allowed actions and state. It measures the visible client's position and size twice after placement and attempts rollback if the window manager ignores or constrains the request. Tiling policies, resize increments and decorations can prevent a match. GTK may adjust the hidden Companion window when it first appears. Its final mapped position cannot be verified by the pre-show hook.

Hiding or exiting restores the peer's floating geometry and previous maximize axes if the same visible client still occupies the paired rectangle. Moving, resizing, maximizing or minimizing the peer can therefore leave it in its new state. There is no background watcher. Restoration is best effort if a tool fails, the display disconnects or the process exits abruptly.

## Web profiles

The shared browser host supplies a stable directory under the app's local data folder for each hex-encoded account name and a separate demo directory. Opening and clearing a profile must use the same path. [Tauri's data_directory](https://docs.rs/tauri/latest/tauri/webview/struct.WebviewBuilder.html#method.data_directory) passes this choice to [Wry's WebKitGTK context](https://docs.rs/wry/latest/src/wry/webkitgtk/web_context.rs.html), which configures website data, caches and persistent cookies. Views using the same profile intentionally share storage. Demo data can persist too. These directories provide separate browser storage within one OS account, without an OS security boundary. Do not remove a directory while a live view still uses it.

## Integration and checks

Call `dock` off the GTK thread immediately before showing the hidden first window. Show it even when docking returns false. Call `restore` on failed show, hide and before event-loop shutdown. A concurrent restore cancels preparation and the worker rolls back before returning.

Run the Rust unit tests in Linux CI. For desktop checks with the packaged app, use the following cases.

1. On X11, record a decorated window's position and size. Dock left and right, then hide twice. Check the original geometry after each cycle. Repeat on a second monitor with a desktop panel.
2. Maximize the peer, dock, then quit Companion. Check that the peer is maximized and that unmaximizing reveals its earlier floating bounds.
3. Resize the paired peer manually, then hide Companion. Verify the manual size survives. Try a peer with a large minimum width and check rollback if it refuses the split.
4. On Wayland or with a utility missing, verify floating launch without changing another application.
5. Switch between two accounts and demo, restart, then clear one account. Check that the other account retains its own session.
