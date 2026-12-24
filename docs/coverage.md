# Feature and test coverage

For every change, review the implementation first, then re-read the final diff for errors, privacy, state transitions and recovery. Update the affected rows. Record the last build tested and keep manual checks separate from synthetic tests. A review is not a test. Keep private reports out of Git.

## Temporary tab identity

Test the web toggle in both directions, saving to a private route and moving between windows. Synthetic fixtures cover the URL flag, a pressed toggle, an Italian accessible label and number visibility. Check the real site after UI changes. The in-page switches and saving were confirmed on the live site before 0.1.16. Regression tests cover stable names, lowest free number reuse, closing background tabs, removing profiles, saving, leaving temporary mode and restarting at #1. On Windows 0.1.16 in the offline VM, closing the only temporary tab and opening another produced #1. Closing #2 of three left #1 and #3 unchanged, then the next tab reused #2. Numbers stay out of the restore list.

## Menu focus

Window, tab, new-tab and browser command menus start with focus on the menu. Arrow Down starts at the first action and Arrow Up at the last. Pointer movement clears keyboard focus from actions. Find Tabs keeps focus in its search field.

## Zoom menu

Chat tabs and Companion Browser share the same zoom controls. The menu fixture checks the single row, centered percentage, symmetric buttons and reset action at 298 and 240 px with a scrollbar.

## Scheduled update checks

The shared scheduler uses wall time and serializes automatic and manual checks. Rust tests simulate time, missed intervals, retry, disabled checks and mode changes. UI fixtures exercise the selector and persistence in compact and wide layouts. Verify physical sleep and a genuine new release separately.

## 0.1.15 Free size and keyboard input

The two Companions share a default size. Check the initial size, manual resize, reset and return from docking separately. Tests cover ownership transitions and numeric bounds. The Windows demo uses synthetic keys. WebKit keyboard fixtures simulate the listener separately from native window smoke tests. Physical keyboards, Option dead keys and live chat focus still need manual verification.

## 0.1.14 Companion placement

[Windows verification](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50949648132) · [Desktop previews](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50949648154)

| Feature | First review | Second review | Automated checks | Further checks |
| --- | --- | --- | --- | --- |
| Exclusive side placement | Store one side and one owner. Default to the first Companion for legacy preferences. | Restore the previous peer on change. Route resize events from both windows through one Windows watcher. | 43 Windows Rust tests passed. Compact and desktop controls verified in CI. | Mixed-DPI desktops and interactive Linux and macOS sessions |

## 0.1.13 First desktop release

[Windows verification](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50944030695) · [Desktop previews](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50944030627) · 6ad2f91

| Feature | First review | Second review | Automated checks | Further checks |
| --- | --- | --- | --- | --- |
| Per-tab page zoom | Restrict commands to tabs in the originating group. | Read the native Windows zoom factor. Normalize missing defaults before checking for unsaved changes. | 42 Rust and 2 frontend tests on Windows. Edge at 340 and 960 px. VM verified independent tabs at 125% and 150%, reset, docked browser zoom and undock. | A DevTools wheel event did not change native zoom. Verify physical Ctrl+wheel. Check WebKit shortcuts on real desktops. |
| Profile isolation | Separate profile directories and tab identity. | Check targeted clearing and unchanged peer storage. | Disposable portable WebView2 profiles shared a marker within one profile. The second started clean. Clearing local storage retained its cookie, then clearing cookies left the first profile intact. | Live provider sign-in and 2FA |
| Startup and gestures | Verify the per-user launch argument. | Check visible windows, excluding invisible utility handles. | VM 0.1.12 registered --tray and started without content windows when invoked with that argument. Single toggle passed. One timing miss on double toggle, then two complete cycles passed. | Full Windows sign-out and sign-in |
| Windows update | Validate the stable release, version, URL, size and digest. | Compare the published hashes and inspect the upgraded binaries. | VM 0.1.12 detected and installed the public 0.1.13 release using both app update commands. Personal setup reopened Main Window and updated the per-user installation record. The portable copy retained its synthetic profile setting and matched the ZIP executable byte for byte. The installed binary differed only in Tauri's three-byte bundle marker. | No real account data used. All-users upgrade and non-Windows updates remain untested. |
| Packages | Match desktop and Windows run commits. | Check all hashes and independently verify the three updater signatures. | Native CI and offline smoke on Linux x64 and both macOS architectures. | No interactive Linux or macOS testing |

## 0.1.12 Windows side resizing

[Windows verification](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50925732971) · [Desktop previews](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50925733001) · b489fcc

| Feature | First review | Second review | Automated checks | Further checks |
| --- | --- | --- | --- | --- |
| Drag the inside edge | Wake the Windows pairing worker on resize. Keep the original placement. | Never hold the pair lock across window messages. Preserve DWM margins, window identity and generation checks. | 41 Windows Rust tests passed. VM changed width to 405, 460, 520, 438 and 380 pixels on both sides via Win32. The measured gap stayed zero in all ten cases. A guest mouse drag on the right-side panel also moved the peer during the drag. Hiding restored the maximized main frame to 1215 × 608. | Third-party minimum widths, mixed DPI displays |

## 0.1.11 attachments and appearance

[Windows verification](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50923937453) · a7a9155 · 40 Rust tests

| Feature | First review | Second review | Automated checks | Further checks |
| --- | --- | --- | --- | --- |
| Send to Chat and Ask | Detect the compact textarea and dedicated files input. Keep the desktop editor path. | Recheck the target after prompt insertion. Bound composer discovery and permit cancellation. | Reproduced the timeout on 0.1.10. On 0.1.11 the signed-out VM WebView kept a 15-character test draft while receiving a 22-byte synthetic attachment. File events were intercepted offline. Both pickers closed and the new-chat fixture received the prompt and file. | Signed-in service acceptance, cloud-backed files, interrupted network |
| Adaptive icons | Use separate Windows system and app theme preferences | Preserve alpha and limit Explorer updates to the registered installation | Rust inversion test and VM checks for light Explorer submenu and Send To icon paths, enable and disable | Pinned shortcuts and live OS theme switching |
| Blue controls | Separate text and switch colors, preserve neutral icon hover | Check settled colors after transitions | Windows Edge primary button text contrast measured 5.22 and 8.61 in light and dark mode. Compact and wide smoke tests passed. | High contrast mode |

## 0.1.10 desktop candidate

[Windows verification](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50920714734) · [Desktop verification](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50920715084) · c736e7e

| Feature | First review | Second review | Automated checks | Further checks |
| --- | --- | --- | --- | --- |
| Alt double-tap | No activation timer or unmodified listener | Physical key on WebKit, WebView2 accelerator on Windows | Synthetic input tests cover plain text, N, P, period and disabled state | Native Option layouts, IME and real chat focus |
| Free Companion size | Both windows use 420 × 612 logical pixels by default, configurable independently of dock width | Reset on leaving side mode or switching owners | Rust owner transition cases | DPI, Wayland placement and multiple displays |

## 0.1.9 desktop candidate

[Windows verification](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50913599230) built bb374e1 with 38 passing Rust tests, zero Svelte diagnostics and Edge smoke checks at 340 and 960 logical pixels. Both package digests were checked before the VM install. The personal installer upgraded an isolated 0.1.8 install during candidate testing. The final candidate installed over that test build.

[Desktop previews](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50913598879) passed 34 Linux tests, 32 tests on each Mac architecture and offline native window and WebKit checks. The packages for this candidate come from the native jobs.

| Feature | First review | Second review | Automated checks | Further checks |
| --- | --- | --- | --- | --- |
| Companion ownership | Keep selection independent of visibility | Revalidate selection after confirmation | Both owners, hidden peer, visible pair, swapped selections. Windows demo confirmed the prompt for a hidden peer and one remaining tab after Yes | Native minimize with pin off |
| Optional Twice | Window, tray, shortcuts and taskbar routing | Keep tabs on disable | Synthetic menus | Physical taskbar double-click |
| Find tabs | Local popup over native web content | Focus, filtering and row indices | Edge compact and wide search, VM popup on maximized main | Multiple monitors and scale changes |
| Main Window and memory | Maximize on first show, skip minimized bounds | Saved geometry and memory target transitions | Rust state tests, VM with saved 800 × 470 bounds opened maximized and restored maximized after minimize | Live ChatGPT render latency. Direct Win32 hide followed by a second launch was inconclusive |
| Companion Browser | Persistent launchers, private reload scope | Splitter limits, host and active tab checks | Edge drag, keyboard, collapse, reopen, stop and reload. VM opened, collapsed and undocked the browser | Site cache behavior and active downloads |
| Profile permissions | Exact ChatGPT origin and saved profiles | Read back WebView2 settings after each write | Native validation and Edge mock changes for camera, microphone and notifications | Real device consent and OS notification delivery |
| Side placement | Use source window on transfers | Visible frame vs work area and fallback bounds | Windows tests for bottom compensation, restored caption and shared edge. VM reproduced failure on focused Twice, then verified identical Twice bounds before and after the fix on 97a8644. Pinned Browser also retained its bounds while Main resized. | Multi-monitor DPI, maximized third-party windows |
| Desktop handoff | Saved chat ID and user-controlled send | Retain explicit user action | User confirmed Open in ChatGPT and Draft in Codex on 0.1.8 | Repeat after official app protocol changes |
| Icon | SVG rotational symmetry and circular bubble | Review 32 and 128 pixel output | Tauri icon packaging | Cached taskbar shortcuts after upgrades |
| Explorer actions | Off by default, per-user menu and Send To | Explicit confirmation, profile and destination checks, no submit | Windows VM checked all four submenu keys, Send To target and arguments, removal, cold-start picker, cancellation and Ask destination | Signed-in ChatGPT, Finder Services and Linux desktop discovery |
| Large attachments | 1 MiB chunks with a 512 MiB ceiling | Offset, destination URL and size checks | Edge synthetic draft, wrong URL and out-of-order tests. A 512 MiB mock file generated one change event in the VM | Live service limits and resource usage across the native bridge |
| Diagnostics | Fixed event and window allowlist | No arguments, error strings or titles in export | Rust rejection tests for synthetic tokens, cookies, file names and URLs | Review metadata before sharing |
| Error banners | Five-second timeout with manual dismissal | Restart timer even for identical errors | Repeated duplicate profile warning in Edge | Background timing while suspended |
| Profile data | Confirm removal before clearing profile | DPAPI session storage on Windows, native cookie stores | Windows backend and synthetic profile dialog tests | Real account revocation and WebKit storage |
| Languages | Six UI locales with separate web locale | Shared Rust and Svelte translation catalog | Catalog validation and compact/wide UI checks | Translation review and OS-specific dialogs |
| Desktop updates | User-confirmed signed packages | Verify public key and checksum before distribution | Verified package digests and Tauri signatures against the embedded public key for AppImage and both macOS updater archives | End-to-end upgrade after an approved release |

## 0.1.8 Windows candidate

[Windows CI](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50892413814) passed 30 Rust tests, Svelte diagnostics, packaging checks and Edge smoke tests at 340 and 960 pixels. The isolated Windows VM upgraded from 0.1.7 to 0.1.8. The earlier 0.1.7 wizard check verified personal scope selected and all-users unselected.

| Feature | First review | Second review | Automated checks | Manual checks |
| --- | --- | --- | --- | --- |
| Themed menus | Local window and command routing | Keyboard dismissal, tab scope and panel size | Windows demo, maximized first launch, tab submenu, Escape and right-click + | Multi-monitor DPI, screen readers |
| Cookie controls | Per-profile commands in Accounts | All-profile scope, confirmation and Google filters | Edge mock verifies placement, scope and cancellation | Sign-out on disposable profiles |
| Theme | WebView2 preferred color scheme | Respect site preferences | Edge emulation preserves System storage and page classes | Real ChatGPT System appearance |
| Open in ChatGPT and Codex | Private conversation URLs only | No auto-send, title, preview or query string | URL and draft unit tests | Installed ChatGPT conversation routing, access across accounts |
| Desktop previews | Native visibility and tab switching | WebKit draft preservation | [Desktop checks](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50892413745) | Window manager and permission behavior on physical systems |

A direct mouse click on Companion Browser in the main window menu opened the floating browser in the VM. UI Automation Invoke left the panel visible on a previous attempt. Retest assistive technology activation separately.

## 0.1.6 development

Build [e878c73](https://github.com/n3me5is-git/open-gpt-companion/commit/e878c7384abf3f245cd2e94cbd6237d076c8d44d) passed [Windows verification](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50876841084) with 29 Rust tests and Edge controls at 340 and 960 pixels. [Desktop previews](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50876843219) passed 28 Linux tests and 26 tests on each Mac architecture. Each preview started the native app and ran the offline WebKit check. These tests do not establish parity for desktop permissions, window management or live authentication.

The Windows VM upgraded from 0.1.5 to 0.1.6. A separate portable demo opened the offline link, toggled pinning, added a tab, docked, collapsed, expanded, detached and closed one tab with another still visible. Pairing Companion Main changed the main window width from 1136 to 849 pixels and back to 1136. The panel collapsed and reopened. Live third-party websites and timed cache reuse remain manual checks.

From tray-only startup, the real Windows tray menu opened a floating browser. After docking and collapsing, the same menu brought the main window forward and reopened the panel. Allow time for cold WebView initialization. In a separate two-window fixture the second maximized window took over when the first was minimized. On dismissal the second returned to maximized and the first recovered its 810-pixel width when restored. The synthetic Alt sequence required Escape to dismiss a system menu.

| Feature | First review | Second review | Automated checks | Manual checks |
| --- | --- | --- | --- | --- |
| Companion Browser | Private view labels and external HTTPS boundary | IPC sender checks, profile isolation, tab lifetime and expiry | Rust URL and pixel bounds cases, Edge mock controls | Real links, site storage and cache expiry |
| Tray and panel | Route by active host | Preserve tabs through collapse and reparent | Offline demo link, toolbar smoke | Focus, DPI changes and tray activation |
| Windows side placement | Match the main HWND only | Suppress temporary geometry writes and restore on unpair | Windows geometry tests | Test with a maximized main window and docked browser |
| Popup override | New-window callback | Exclude main navigation and reset on disk | Scheme tests | Provider redirects and second-factor authentication |

## Desktop preview checks

| Feature | First review | Second review | Automated checks | Manual checks |
| --- | --- | --- | --- | --- |
| macOS | AX trust and stable storage identifiers | Restore guards and logical coordinates | Target-specific Rust tests, offline WebKit smoke | Real permissions, multi-monitor and login |
| Linux | X11 identity, rollback, Wayland fallback | Command arguments, WebKit paths | Target-specific Rust tests, virtual display | Compositors, tray availability and login |

## 0.1.5 development

[Windows build bcb92d6](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50869257566) passed 25 Rust tests and both Edge widths. The VM upgrade from 0.1.4 and tray-only demo restart into Main passed. During 0.1.5 checks the native close dialog supported both answers, the plus menu opened a temporary chat and both sides of a maximized custom-frame fixture measured zero visible gap. One minimized-peer restore failed, then passed on repeat. Retest on real desktops.

| Feature | First review | Second review | Automated coverage | Remaining checks |
| --- | --- | --- | --- | --- |
| Tray reload | Single-use main window override | Clear override before child launch | Windows demo restart scenario | Tray-only startup after reboot |
| New tab menu | Explicit chat types | Left-click defaults preserved | Edge two choices, Rust both defaults | Native pointer interaction |
| Visible seam | DWM physical frame bounds | Restore corrected placement, guard stale metrics | Rust left/right edge fixtures | Mixed DPI |
| Side panel | Size peer before showing window | Custom frames, minimum width and restoration | Rust split and style checks | Real Codex at different scales |
| Browser menu | Disable default WebView2 menu | Active tab scope and stale targets | Edge window and tab menu tests | Native browser right-click |
| Companion close | Confirm the other visible viewer | Revalidate after dialog, hide and undock owner | Rust swap, hidden peer and reopen | Native dialog and window visibility |
| Active tab fallback | Prefer existing tab unless configured | Background isolation and temporary defaults | Rust in all three windows, Edge preference round trip | Live drafts |
| Worldwide Google cookie scope | Offline published domain set | Exact suffix boundary, no values inspected | Rust regional and unrelated host fixtures | Disposable signed-in profile |

## 0.1.4 development

[Windows build 8698633](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50864548465) passed 19 Rust tests, two model tests, three packaging tests, one Python distribution test and Edge smoke checks at 340 and 960 pixels. Svelte reported zero errors and warnings.

Windows VM checks passed for the personal installer upgrade from 0.1.3, the portable offline NN gesture with an empty editor, hiding Companion Main with Minimize and minimizing the main window. Earlier 0.1.4 candidate 6c666f6 also passed a mouse-driven native menu check and a separate smaller tab menu check. Synthetic Home + Enter did not reliably activate the first native menu item. Verify keyboard interaction manually.

| Feature | First review | Second review | Automated coverage | Remaining checks |
| --- | --- | --- | --- | --- |
| Window and tab popups, scrollbar, size reset | Native menu placement and scope | Background selection and lazy saved URLs | Edge menu adapter, tab targeting | Keyboard activation, monitor scaling, docking |
| Per-tab profile | Fresh WebView identity | Selection, temporary flag and default isolation | Rust session and Edge fixtures | Two signed-in accounts |
| Theme | System preference | Root mutation handling | Edge fixtures | Live site updates |
| Browsing data | Separate WebView2 flags | Explicit profile and confirmation | Edge modal cancellation and dispatch | Live profile persistence |
| URL tabs, minimize | HTTPS and shell-origin filtering | Local IPC boundary, window-specific minimize | Rust URL cases, Edge form fixture | Cross-origin redirects |
| Google cookies | Domain metadata only | Suffix boundaries and cancel path | Rust domain fixtures, Edge confirmation | Disposable Google profile |
| Authentication | HTTPS provider popup scope | Fixed navigation event labels without URLs | Rust origin cases | Live post-2FA redirect |
| Local reset | Named targets on next start | Marker consumption and file scope | Rust isolated fixture | Restart on installed build |

## 0.1.3 development

[Windows build e9d5b42](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50852232982) passed 14 Rust tests, two model tests, three Node packaging tests, one Python distribution test and Edge smoke checks at both widths. Svelte reported zero errors and warnings.

| Feature | First review | Second review | Evidence | Remaining checks |
| --- | --- | --- | --- | --- |
| Personal setup | Current-user scope | Old installation path and passive flags | Earlier personal-only installer verified asInvoker and upgraded 0.1.2 in place on a non-admin Windows VM account | Interactive startup opt-in and uninstall data checkbox |
| Machine setup | All users via UAC | HKLM and machine.install | Unified setup pending VM verification | Elevated installation and multiple Windows accounts |
| Portable ZIP | Explicit file list and local data root | Preserved Data and disabled startup integration | Extracted package ran in the VM with WebView2 data under Data. ZIP allowlist and extraction tests passed. | Removable media and update after a live release |
| GitHub updates | Stable releases, exact version and scope | SHA-256, size, URL, confirmation and restart | VM check found no newer release. Synthetic UI preview and cancel, digest fixture, package rejection and Windows replacement probe passed. | End-to-end upgrade from a newer published release, UAC cancellation |
| Publication | Approval gate | Check both packages and checksum order | Unified release pending CI | Publish only with explicit owner confirmation |

## 0.1.2 development

[Windows build e8431c9](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50696127149) passed 12 Rust tests, two model tests, three packaging tests and the Edge suite at both widths. Svelte reported zero errors and warnings.

The installed build passed the following Windows VM scenario with the companion on each side. On a 1215 × 608 work area, show the 380-pixel companion over an 810 × 470 window. Check that the peer fills the remaining 835 × 608 space. Minimize it, maximize a second window, and verify that the latter fills the same space. Hide the companion and verify that the second window returns to maximized while the first stays minimized. Restore the first window and check its original position and dimensions. In offline demo, WebView2 accepted both the low and normal memory targets while switching tabs. This verifies API calls only, not a particular memory reduction.

| Feature | First review | Second review | Automated coverage | Remaining checks |
| --- | --- | --- | --- | --- |
| Side pairing | Monitor work area and width cap | Preserve minimized state and manual changes | Rust split tests, Edge settings | Physical mixed-DPI monitors, elevated windows and monitor removal |
| Floating composer | Scoped style with original form | Removal on disable and transfer | Edge style insertion and removal | Live voice, attachments and long messages |
| History | Current controller only | Direction checks and navigation policy | Edge menu visibility | Signed-in ChatGPT back and forward |
| Lower memory target | Only unselected views | Reset on selection or preference change | Edge toggle and Windows build | Measure process memory under load and during live streaming |

## 0.1.1 development

[Windows build f7b4a8b](https://github.com/n3me5is-git/open-gpt-companion/actions/runs/50692368566) passed 11 Rust tests, two model tests, three packaging tests and the Edge smoke suite at 340 and 960 pixels. Svelte reported zero errors and warnings.

The installed x64 build ran in an isolated Windows VM. With Alt+Space reserved by a test process, the toolbar warning opened Shortcuts and explained the conflict. After releasing it and restarting the app, the warning disappeared. A double press opened the second window next to the first, a single press hid only the first and a double press hid the second. Moving a local draft into the main window preserved both the text and the page identifier. These tests used the offline demo.

| Feature | First review | Second review | Automated coverage | Windows verification still needed |
| --- | --- | --- | --- | --- |
| Companion selection and Move | Session ownership | Live reparent and rollback | Rust selection and swap | Baseline VM move both ways passed. Check streaming and file drafts. |
| Saved copies | Same profile, separate view | Private URL filter | Rust routes, Edge menu | Two signed-in saved views |
| Temporary copies | Move only | One responsive viewport per controller | Synthetic layout fixture | Independent dual rendering unsupported |
| Load with Context | Source stays open | Reject stale tabs, unknown targets and private links | Rust validation, synthetic Edge profile selection | Two signed-in accounts and workspace restrictions |
| Ordering and tab finder | Stable tab identities | Keep selected tab and profile | Edge drag, search and buttons | Touch and long lists |
| Restore | Private routes only | Revalidate profile and URL at startup | Rust ordering, exclusions and selections | Restart after sign-in and network loss |
| Profile isolation | Per-account directories | Cookie and cache scope | No live credentials in CI | Two accounts, logout, reconnect |
| Global shortcut | Windows registration | Preserve old binding and unrelated settings | Synthetic conflict and key normalization | Physical keyboard, other shortcut managers and modifier release timing |
| Local shortcuts | Preserve ordinary input | No plain-key gesture | See Alt double-tap above | Live site after moving tabs |
| Theme and user code | Separate built-in and custom paths | Preserve code in safe mode | Rust policy and Edge settings | Live site styling and language precedence |
| Diagnostics | Fixed event fields | Bounded memory and export path | Rust label filter and Edge controls | Local file export and review |
| Layout | Scale and resize | Monitor fallback | Geometry tests and Edge at 340 and 960 px | Physical multi-monitor DPI |
| Windows shell | Tray and launch arguments | Skip autostart and jump list writes in demo | Packaging checks | Baseline VM tray startup passed. Test real logon, pinning and double click. |
| Media and files | Permission origin | WebView2 default consent | Synthetic Edge media and blob download | Physical devices, prompt denial and actual ChatGPT transfers |
| Official app | Private URL or Codex draft | No automatic send | Rust URL cases | Verify the installed handler and unsent draft on each platform |

## Reference projects

- [Desktop Client](https://github.com/try-for-lamenting/chatgpt-desktop-client) inspired tabs, profiles, move and context transfer. Shared links require a user action. No cookie snapshots or import/export. Tab and account ordering use pointer dragging or accessible buttons. Session restore loads saved pages on demand.
- [Quick Chat](https://github.com/shuaibird/Quick-Chat) inspired a compact persistent window. Browser history is optional. Remapping more website shortcuts is pending. The app leaves other clients’ preferences untouched.
- [AI Float Browser](https://github.com/aanmolshresthaa/ai-float-browser) inspired pinning, geometry and tray controls. The optional composer style preserves native page controls. Transparent overlays and other providers are outside this build.

Tests here exercise this implementation. No upstream test suite has been imported or executed.
