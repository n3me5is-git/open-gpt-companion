<img src="src-tauri/icons/128x128.png" width="72" alt="Open GPT Companion icon">

# Open GPT Companion

[![Windows build](https://github.com/n3me5is-git/open-gpt-companion/actions/workflows/windows-build.yml/badge.svg)](https://github.com/n3me5is-git/open-gpt-companion/actions/workflows/windows-build.yml) · [MIT](LICENSE) · Windows x64 · English, Italian, Spanish, German, French and Portuguese

**Keep two ChatGPT conversations in view while you work.** Put a research chat beside your document, bring up a second conversation for a quick question, and open a cited page in a private browser panel. Each window remembers which chat you were using.

![Main Window with a floating image conversation and a second chat at the right edge](docs/images/dual-companion.png)

*Three conversations in view. Companion Main sits on the right, while Companion Twice floats over Main Window. This example uses an anonymized screenshot.*

[Visual tour](docs/gallery.md) · [Choose a layout](#choose-a-layout) · [Try the two Companions](#try-the-two-companions) · [Companion Browser](#companion-browser) · [Send a file](#files-from-the-desktop) · [Windows packages](#windows-packages) · [macOS and Linux](#desktop-previews)

This independent desktop client uses the ChatGPT website. It is not affiliated with or endorsed by OpenAI. You sign in on the website. No API key is required. Feature availability depends on your account and the web service.

**[Download the latest release](https://github.com/n3me5is-git/open-gpt-companion/releases/latest)** · Windows x64 installer or portable ZIP · Linux x64 AppImage or DEB · macOS Intel or Apple Silicon DMG or ZIP

**Linux and macOS are experimental and untested on real desktops.** Automated build and smoke checks cover only part of the experience. Forks and pull requests are welcome, especially for platform-specific improvements.

This [MIT-licensed](LICENSE) project started as a personal tool. It comes without any commitment to ongoing maintenance, updates, support, issue triage, pull request review or merging.

## Choose a layout

| When you want to… | Use | What happens |
| --- | --- | --- |
| Write or review a long conversation | **Main Window** | Keep a full workspace with its own tabs. Move a live chat here when a small window gets crowded. |
| Ask a quick question | **Companion Main · Floating** | Show or hide a compact chat over the current app. Unpin it when you want other windows to cover it. |
| Read an answer beside your editor | **Companion Main · Left or right** | Give the chat a strip of screen space. A supported foreground window shrinks to fit and returns to its previous size when you hide the panel. |
| Compare two answers | **Companion Twice** | Keep another conversation visible in an independently positioned window, even while the first Companion is attached to your editor. |
| Check a link without losing your place | **Companion Browser · Docked** | Read external sites in tabs to the right of ChatGPT. Drag the divider to adjust the split or collapse the panel while keeping the pages open. |
| Keep a reference on another monitor | **Companion Browser · Detached** | Move the browser into its own window, optionally pin it above other apps, or send a page to your regular browser. |

**Two kinds of side panel.** Either Companion can sit beside another desktop window. The docked Companion Browser sits *inside* Main Window. You can use both together. On Windows, the browser can collapse automatically while the side Companion is taking up space.

### Adjust a tab's zoom

Right-click a chat or Companion Browser tab. Use **−** or **+** to adjust the page, or click the percentage to return to the default. **Settings → General → Default zoom for new tabs** starts at 100% and accepts 50% to 300%. The tab strip and menus keep their size. In Companion Browser you can also hold Ctrl while scrolling over the page (Command on macOS).

## Try the two Companions

1. On Windows press <kbd>Alt</kbd> + <kbd>Space</kbd> to bring up **Companion Main**. Start a conversation or select an existing tab.
2. Hold <kbd>Alt</kbd> and tap <kbd>Space</kbd> twice quickly to open **Companion Twice**. The first chat stays where it is. If there is no spare tab, Twice opens a new one.
3. Pick a different chat in each window. Both Companions share a tab strip and remember separate selections. Selecting the other window’s active tab swaps the two views. For saved chats you can optionally open independent views instead.
4. Right-click a tab and choose **Move to Main Window** to continue on a larger canvas. A move keeps the live page, including a temporary chat. **Copy** opens a separate view of a saved chat.

Launching from Start, the desktop or the executable opens the Main Window, including when the app is running in the background. **Start with Windows** starts in the tray with all windows hidden. **Tray icon click** affects only the notification area. Right-click the taskbar icon to open either Companion directly.

Hold **Alt** (**Option** on macOS) and tap **N** twice to open a new tab in the current chat window. The first tap can happen at any time. Press the second within 380 ms without releasing Alt. Ordinary typing stays in the composer.

## More ways to work

- **Keep work and personal chats apart.** Choose a profile per tab and search by title or profile. [Load with Context](#load-with-context) opens an explicitly shared conversation under a different profile.
- **Start from a file.** On Windows, [Ask Open GPT Companion](#files-from-the-desktop) offers a new chat in any enabled window. **Send to Chat** lists open tabs with each window’s active chat first. Review the destination before attaching.
- **Numbered temporary chats.** Temporary #1, Temporary #2 and later tabs use the lowest available number across all windows. Closing, saving or leaving temporary mode frees a number for reuse. Other temporary tabs keep their names even when moved or reordered. Switching off temporary mode returns to New chat. Saving a conversation replaces the number with its ChatGPT title when available.
- **Choose how much to keep.** Make new chats temporary by default or right-click **+** to choose each time. Session restore keeps private chat URLs, tab titles, profiles, order and selections locally. Pages load on demand. Temporary chats and unsent drafts are excluded.
- **Free window size.** Both Companions start at 420 × 612 logical pixels. Choose a width and height in Settings → General. Reset Companion size and switching back from side mode use those values. Reopening a manually resized window preserves its size.
- **New tab in any chat window.** In Settings → Shortcuts, turn the Alt double-tap on or off. Select **Double-tap key** and press a character such as P or a period. Escape cancels.
- **Continue in the official app on Windows.** Open a saved conversation in ChatGPT or prepare a Codex draft with a private reference. Review the draft before sending it.
- **Make the interface yours.** Choose light or dark mode, separate app and web languages, a floating composer and custom shortcuts. Advanced users can apply their own CSS and JavaScript. Only use code you trust.

[Window and tab behavior](#work-with-windows) · [Accounts and privacy](#accounts-and-privacy) · [Feature and test coverage](docs/coverage.md) · [Diagnostics and offline tests](docs/testing.md#diagnostics)

## Companion Browser

![A poem stays open beside a web search in the docked Companion Browser](docs/images/docked-browser.png)

*An anonymized example of the docked browser. Drag the divider to give either page more room.*

Choose **Companion Browser** in the window menu or enable it in **Settings → Companion Browser** to open external HTTPS links in private tabs. Use the tray entry to return to the current tab. When there are no tabs, the tray opens your configured new tab page. Choose a blank page (default), Google or a custom external HTTPS address. The selected home address is stored in settings. Avoid private links and tokens there.

While Companion Browser is enabled, Main Window keeps two buttons available even after the last browser tab closes. The panel button opens, docks or collapses the browser. The window button opens, detaches or raises it. Collapsing keeps pages alive. Closing the browser ends the session. The floating window starts unpinned and has its own minimize and maximize/restore controls.

Drag the divider or use the arrow keys to adjust panel width. Double-click the divider for 100%. Settings → Companion Browser sets the starting width for future sessions between 50% and 150% of the responsive layout. At 100% the panel normally occupies 40% of Main Window. The divider takes another eight logical pixels.

Enter a domain or HTTPS URL and press Enter. Stop replaces Reload while the page loads. On Windows, right-click Reload to bypass the cache or clear the private browser profile’s disk cache before reloading. The latter affects resources shared across Companion Browser tabs. It leaves ChatGPT account data alone. Opening a page in the system browser uses that browser's regular privacy settings.

Browser tabs are separate from ChatGPT profiles and session restore. The app does not extract citations or maintain a browsing history. Private mode does not hide traffic from websites or networks. Downloaded files remain on disk. Windows can optionally retain cached resources for 1–24 hours of inactivity within the same process. Site data is cleared before reuse. Failure to clear discards the cache. Temporary profile folders are removed on a best-effort basis, including a cleanup attempt at startup.

On Windows, the side Companion can resize the main app window. You can exclude the main window or collapse the docked browser for the duration of the pairing. The other Companion stays free.

**Sign-in troubleshooting** temporarily allows web pop-ups in the chat profile and bypasses link routing. Enable it only for trusted sign-in flows. It resets on restart.

## Optional window and browsing controls

On Windows, drag the inside edge of a side Companion to adjust the neighboring window as you work. Drag the right edge when docked on the left, or the left edge when docked on the right. Hiding the Companion restores the paired window. The next session starts at the width saved in Settings.

<details>
<summary>Watch the settings tour · 12 seconds</summary>

![Settings scroll from language and theme through Companion layout, browser, shortcuts and dark mode](docs/images/settings.gif)

[Open the still screenshots](docs/gallery.md#settings) to read each section at your own pace.

</details>

In **Settings → General**, choose which controls to enable.

- **Companion placement (0.1.14+)** offers **Free**, **Dock left** and **Dock right** for each window. Choosing a side for either Companion automatically sets the other to Free. Both can stay free. Set a preferred width of 360–720 logical pixels. Hide and reopen the Companion over the target to apply changes. The side panel uses at most 45% of that monitor’s work area. If the foreground app cannot be resized, the Companion falls back to free placement with a notice.
- **Floating composer** visually separates the original ChatGPT editor from responses in both companions. It leaves the page’s input, attachment and voice handlers in place. Website changes may affect styling.
- **Back and forward controls** use per-tab WebView2 history. Right-click the active tab to find these commands and Reload. The embedded browser's standard context menu is disabled. Navigating away may discard drafts.
- **Save memory on inactive tabs** asks supported WebView2 runtimes to lower memory use on unselected tabs. It does not discard or reload them. Keep selected tabs ready to preserve normal priority for the current tab of each window.

On Windows, when Companion Twice or a pinned Companion Browser has focus, side placement looks for an eligible window underneath on the same monitor. An unpinned browser can be paired like any other resizable window.

Docking does not reserve desktop space. A newly maximized foreground window on the same display can replace the paired window. Minimized windows stay minimized. Manually resizing the paired window cancels its automatic restoration. Fixed windows, owned dialogs and exclusive full-screen applications are outside the supported workflow. Elevated apps may refuse resizing. A forced termination can leave a paired window resized.

## Load with Context

With two or more profiles, open a saved conversation, use ChatGPT’s Share dialog to review the audience and copy a shared link. In Window menu → Active tab actions → Load with Context, choose another profile, paste the link and open a new tab. Verify the destination profile is signed into the intended account. The selected profile name is a local label. ChatGPT controls access and continuation. A personal share link may be readable by anyone who obtains it. The app checks the link format but cannot verify that it represents the current conversation. No cookies are copied between profiles. The original stays open.

## Desktop previews

| Platform | Install | Run without an installer | Side placement |
| --- | --- | --- | --- |
| Windows x64 | Personal or all-users setup | Portable ZIP with local Data folder | Windows desktop |
| macOS 14+ · Apple Silicon or Intel | DMG | Extract the application ZIP | Requires Accessibility permission |
| Linux x64 | Debian package | AppImage | X11 with supported window manager. Use floating mode on Wayland. |

GitHub Actions builds a [Linux x64](docs/linux.md) Debian package and AppImage plus a [macOS 14+ Apple Silicon and Intel](docs/macos.md) DMG and application ZIP. See [Desktop previews](https://github.com/n3me5is-git/open-gpt-companion/actions/workflows/desktop-preview.yml) for the status of each platform. Artifacts are staged before the offline WebKit smoke test. Check the result for the exact build before installing. The macOS preview uses an ad hoc signature and has no Apple notarization.

Both previews use WebKit, share the Rust tab model and offer an optional side panel. The shortcut defaults to Alt+Shift+Space (Option+Shift+Space on macOS). The second activation is timing based. Option or Alt double-tap is available in chat pages. Other local remapped shortcuts are limited to the shell when focus is inside a remote page. WebView2 memory controls, granular cache and localStorage clearing, factory reset and Jump Lists remain Windows features. The Linux package needs a tray host for tray integration. Use X11 for docking. On macOS docking requires Accessibility access.

The macOS app and Linux AppImage support user-confirmed updates from a stable release with a signed Tauri payload and `latest.json`. Move the app to a writable location first. For Debian packages use the system package manager. The AppImage and extracted macOS app can run without an installer. They keep profiles in the standard user data directory. An updater signature verifies a package against the embedded public key. Apple notarization and Windows publisher certificates are separate.

## Files from the desktop

Enable **Settings → General → File manager context menu** and save. Disable it and save to unregister before moving or deleting a standalone copy. The integration is per user and off by default.

- In Windows Explorer, right-click one local file. Look under **Show more options** on Windows 11. Choose **Ask Open GPT Companion** and a window to start a new tab with your default profile and temporary chat preference. A starter prompt is editable.
- **Send to → Open GPT Companion** and **Send to Chat** let you pick an existing tab. The selected tab in each window appears first. Shared Companion tabs appear once. Check the full path and profile before choosing **Attach file**. Close the picker to cancel.
- Linux previews provide Nautilus scripts and a Dolphin service menu. macOS previews provide Finder Services. File manager discovery, permissions and menu layouts vary. Restart the file manager if needed.
- The picker displays **Waiting for ChatGPT…** while looking for an editable composer and file control. If they do not appear within 15 seconds, check that you are signed in, the chat permits attachments and the editor is visible. You can cancel while waiting. Once the file has reached the website, closing the picker cannot recall it.
- Attaching can immediately upload data to ChatGPT. The app does not submit the message. Check the attachment in the composer before sending. The handoff depends on ChatGPT's web controls, which can change. One file up to 512 MB per action. [OpenAI limits](https://help.openai.com/en/articles/8555545-file-uploads-faq) include lower caps for images and spreadsheets. Large files can take time and use memory in the WebView.

## Profiles and permissions

Clearing cookies retains the profile entry. Removing a profile closes its tabs and clears local browsing data after confirmation. Windows protects saved session URLs and titles with user-scoped DPAPI. WebView cookies remain under the browser engine's control. Keep profile directories private. In **Permissions**, Windows users can reset or change WebView2 permissions for ChatGPT per profile. System privacy settings still apply.

In **Settings → Permissions → Input devices** on Windows, choose a microphone and webcam for the selected profile. If only System default appears, grant permission in a ChatGPT tab first and refresh. Check the live level or camera preview, then save. The selection applies to the next call.

## Windows appearance

The desktop controls use blue highlights in both themes. Windows can use separate colors for the taskbar and applications. The running app follows the system theme for the tray and window icons and the application theme for Explorer file actions. On light backgrounds the logo is black with a white outline. The pinned Windows shortcut may keep the installation icon from the shell cache.

## Windows packages

| File ending | Use |
| --- | --- |
| `-x64-setup.exe` | Personal by default (LocalAppData, no administrator access). Choose All users for Program Files and approve UAC. Each account controls startup in Settings. |
| `-x64-portable.zip` | Extract to a writable folder and run Open-GPT-Companion-Portable.exe. Keep the executable name and the Data folder together. Requires WebView2. |

Personal setup offers a destination. Finish offers a desktop shortcut and a separate option to open the main window. Personal setup can enable tray startup on first installation. Existing personal installations can be updated in place. To switch scopes, quit the app, uninstall the previous scope with data removal unchecked, and install the new one. Confirm each Windows account has removed its personal installation before deploying system-wide. Removing data is optional and applies to the uninstalling profile. Portable mode leaves the Windows startup setting alone and skips jump-list registration.

### Updating

In **Settings → Advanced → Updates**, choose every 1, 6, 12 or 24 hours, only at startup, or manual only. The default checks at startup and every six hours, including while the app stays in the tray. Previously disabled checks stay manual. Save to apply changes immediately. After sleep, one overdue check runs within about a minute. A failed periodic check retries after 15 minutes. **Check for updates** works in every mode. A newer stable GitHub release adds an update arrow to the toolbar. Review the version, save any drafts and confirm **Update and restart** to download the matching package. A personal installation stays personal. A machine installation prompts for elevation. Older all-users builds looking for a separate installer need one manual upgrade using All users. Portable updates replace the executable and keep Data. If a replacement fails, close all copies and extract the new ZIP over the old folder. Keep the Data folder private.

Windows updates use GitHub’s release API and SHA-256 asset digest over HTTPS. This trusts the repository and GitHub. Packages lack an independent publisher signature. Only stable releases qualify. Development builds in Actions are excluded.

## Install a development build

1. On Windows x64 with the Edge WebView2 Runtime, open the [Windows build history](https://github.com/n3me5is-git/open-gpt-companion/actions/workflows/windows-build.yml). Choose a successful run on `main` and download **windows-x64** while signed into GitHub.
2. Extract the archive. In PowerShell, run `Get-FileHash .\*.exe -Algorithm SHA256` in the extracted folder and compare it with `SHA256SUMS.txt`.
3. Run the installer only if you trust the source. Development installers are unsigned. Windows may show a publisher warning.

See [Releases](https://github.com/n3me5is-git/open-gpt-companion/releases) for installers and portable downloads.

## ChatGPT permissions on Windows

Open **Window menu → Settings → Permissions**, select a saved profile, and choose **Ask**, **Allow** or **Block**. Changes apply immediately to https://chatgpt.com in that WebView2 profile. Ask removes a stored decision, including an earlier denial. The controls cover microphone, camera, notifications, location, clipboard reading and multiple automatic downloads. Refresh permissions to check decisions made in a site prompt. Other profiles and Companion Browser have separate storage.

Stop active calls or recordings and reload the affected tabs after saving drafts. Windows device privacy controls still apply. Site notification permission allows WebView2 to display notifications requested by the site. Delivery depends on ChatGPT, Windows notification settings and the running browser. No background push service is installed.

## Work with windows

| Action | Result |
| --- | --- |
| Press Alt + Space | Show or hide Companion Main. An unpinned window in the background comes forward. |
| Hold Alt and tap Space twice quickly | Toggle Companion Twice without toggling the first window. |
| Alt double-tap does nothing | Check Settings → Shortcuts after upgrading. An existing disabled Alt setting stays off. Choose another key if your desktop or keyboard layout uses the combination. |
| Select a tab already visible in the other companion | Swap selections. For saved chats you can enable independent views. |
| Use the tab menu to move a chat | Transfer the live page between the main window and a companion. |
| Copy a saved chat | Open its private URL in the same profile. Drafts and scroll positions are independent. |
| Close a companion tab | Remove it from both companion tab strips. A separate copy in the main window stays open. |

**Settings → General → Enable second Companion** is on by default. Turning it off hides Companion Twice, releases its selection and keeps its tabs in Companion Main. The tray, window menus and tab destinations follow this preference. On Windows the installed app also updates its taskbar tasks.

When each Companion has one of the only two tabs selected, closing one hides its window if visible and leaves the other selection intact. Closing the other Companion’s selected tab asks for confirmation even if that window is hidden or minimized. Reopening the hidden Companion creates a tab if there is no spare.

**Settings → General → After closing the active tab** selects another tab by default or starts a new chat using the default profile and temporary mode preference. Closing an unselected background tab keeps the current selection. The two-window rule takes priority over this setting.

Open the chevron at the start of the tab strip to search by title or profile. At 640 logical pixels and above, search opens over the current page. Narrow windows use the full tab list. The presentation is chosen when you open the list.

Click **+** to follow your default. Right-click **+** to choose a regular or temporary chat explicitly. The last tab is replaced automatically. The main window has its own tabs. Each companion remembers its position and pin state. Inside the app, key assignments are listed under **Settings → Shortcuts**. Choose another global binding if Windows or another app has already registered it.

Main Window opens maximized on its first appearance in each app process. Saved bounds still determine its monitor and restored size. Hiding or minimizing a window keeps the current session’s size choice.

In Windows settings under General, **Save memory on inactive tabs** defaults to off. With it enabled, **Keep selected tabs ready** defaults to on for Main Window and both Companions. Turn it off to allow WebView2 to lower the memory target for selected tabs while their windows are hidden or minimized.

Use the tray menu to access windows, profiles and settings. Enable **Start with Windows** to start in the tray. Reload from the tray or taskbar restarts in the main window, even after tray-only startup. Reload from the active tab menu refreshes only that page. Closing a window hides it. Quit ends the process. Save important work before reloading or quitting.

## Accounts and privacy

Choose a default profile in **Settings → Accounts** for new tabs. Right-click a tab → **Switch profile** to start a fresh chat in that slot without changing other tabs. Save drafts first. Temporary chats cannot be recovered. Tabs in one profile share browser data. Use **Load with Context** for an explicit handoff via a shared link.

**Advanced → Browsing data** asks for confirmation before every operation. Disk cache clearing covers every configured profile and preserves cookies. Cookie removal and localStorage removal are separate, per-profile operations. Open sites may recreate storage. Reset restarts the app, removes local profiles, settings, tab history, window positions, diagnostics and cached updates, and turns off startup. Saved chats on ChatGPT and files downloaded outside the app remain intact.

**Clear Google cookies** targets the 187 [Google domains](https://www.google.com/supported_domains) bundled with this build and their subdomains in one profile. Other Google services may sign out. ChatGPT cookies remain. Use **Advanced → Open a website** to open a trusted HTTPS URL in a selected profile. Normal navigation stays on the original origin or the built-in service allowlist. External sites are excluded from tab restoration.

Window, tab and new-chat menus use a compact themed panel. Choose **Active tab actions** or right-click a tab for tab-specific commands. Right-click + for explicit normal and temporary chats. Copy is available only for saved chats. Light is the initial theme. On Windows, choose System in ChatGPT appearance to follow the WebView2 color scheme. Explicit site preferences take priority. The web language preference and app language are independent. ChatGPT may override the browser preference.

Custom CSS and JavaScript run in the context of your ChatGPT page. Only use code you trust. To recover, fully quit and launch with `--safe-mode`. See [privacy](docs/privacy.md) and [security](SECURITY.md).

### Choosing a microphone or webcam on Windows

Open **Settings → Permissions**, choose a profile and use **Input devices**. If the list is empty, grant access in a ChatGPT tab for that profile, return to the tab, then refresh permissions. Save your selection before starting the next call. The app stores the selected site-specific IDs locally. Opening the list does not start a stream. The optional local preview has separate permissions and may briefly open the default device on first use to match the selection by name. It stops after 30 seconds or when dismissed. The preview does not save or upload media. If a device is unplugged or its ID changes, select a replacement or return to **System default**. Device selection applies to supported ChatGPT web capture requests.

## Limits of this preview

- Temporary chats can be moved. Copy is unavailable because a second document cannot reliably retain a temporary conversation with a separate responsive layout.
- **Open in ChatGPT** uses the Windows packaged ChatGPT app's registered URL activation arguments for a saved conversation. The target app must be installed and signed in to the correct account. Routing depends on the installed version.
- **Draft in Codex** asks the installed official app to open a draft containing a private conversation URL. You decide whether to send it. Access to the conversation is not guaranteed. The draft includes the cleaned URL and conversation ID as plain text, without a cached transcript.
- Taskbar activation depends on Windows shell behavior. Use the tray or Jump List for explicit window selection.
- Sign-in providers may restrict embedded browsers. Site changes can affect shortcuts, temporary mode and themes. Confirm the temporary indicator on the website before sending sensitive content.

## Build from source

Install the [Windows prerequisites for Tauri](https://v2.tauri.app/start/prerequisites/), stable Rust MSVC and Node.js 22 or later. From the repository root run:

```powershell
npm ci
npm run check
npm test
npm run tauri dev
```

For an installer run `npm run tauri build -- --bundles nsis`. The output is under `src-tauri/target/release/bundle/nsis`.

[Architecture](docs/architecture.md) · [Test checklist](docs/testing.md) · [Release process](docs/releases.md) · [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md)

## Inspiration

[ChatGPT Desktop Client](https://github.com/try-for-lamenting/chatgpt-desktop-client), [Quick Chat](https://github.com/shuaibird/Quick-Chat) and [AI Float Browser](https://github.com/aanmolshresthaa/ai-float-browser) inspired the window, focus and presentation design.
