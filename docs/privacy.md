# Privacy and safe testing

Open GPT Companion is an independent desktop client. ChatGPT Web handles sign-in and conversation processing. Use the service's own controls for account history and data retention. Closing a tab only removes a view.

## Local data boundaries

Windows input previews use the settings window to show live video or an audio level locally. Stop the preview or leave the panel to release the input. Saved device preferences can identify hardware. Review camera and microphone permissions separately for each profile.

By default the app stores saved private conversation URLs, profile labels, tab order and selection in tabs.json in the app configuration directory. Windows protects the restore list, including tab titles, with user-scoped DPAPI. Linux and macOS store the list as plain JSON. Disable Restore saved tabs on startup and save to remove this list. Temporary chat tabs, shared links, URL queries and message drafts are excluded. WebView2 maintains its own browser data separately.

Treat profile directories, cookies, browser storage, settings, custom scripts, logs and crash dumps as sensitive. Use distinct WebView2 profiles for accounts. Never serialize login cookies into app settings. Account labels are local identifiers and can reveal identity.

Clear cache removes only WebView2 disk cache. Clear local storage removes localStorage for one profile. Clear Google cookies checks domain metadata in the chosen profile without reading cookie values and removes cookies for the bundled [Google domain list](https://www.google.com/supported_domains) and its subdomains. Separate services such as youtube.com are excluded. The full reset removes managed profile folders and app settings on restart. These commands require confirmation. Clearing cookies can sign out every tab using the affected profile. Test with disposable accounts. Neither operation deletes remote conversation history. Downloads and user-saved screenshots can remain outside the profile. Temporary mode does not guarantee erasure of local files.

## User-controlled access

- Review microphone and camera permission requests against the requesting origin. Test denial and revocation as well as acceptance. Check OS capture indicators when hiding a window.
- Upload only files intended for the website. Treat downloads as untrusted until reviewed.
- Keep custom CSS and JavaScript empty by default. Scripts may read private content or act as the signed-in user. Restrict injection to the intended ChatGPT origin and exclude login pages and third-party frames. Never paste unreviewed code.
- A saved conversation reference can disclose its private URL to another app, clipboard history or a different signed-in account. Require a deliberate action. Never create a public share link as a fallback. Verify the destination before submitting a draft.

## Public repository

Use fictional accounts, generated fixtures and placeholder conversation IDs. Do not upload captured HTML, browser profiles, cookies, tokens, private URLs, screenshots of real chats, clipboard dumps or raw traces. Inspect logs and issue attachments before sharing. Reproduce sensitive failures with a synthetic page. Report security issues privately to the maintainer and omit secrets.

Update checks contact GitHub for release metadata without sending account data or conversation links. Windows uses the GitHub API. macOS and Linux AppImage use the release manifest. Choose Manual only in Settings → Advanced to disable startup and periodic network checks. Installation requires a separate user action. The portable Data folder contains sensitive local state. WebView2 logins can be tied to the Windows profile and might require a new sign-in on another PC.

The Windows artifact allowlist consists of one NSIS installer, the portable ZIP and SHA256SUMS.txt. Inspect the bundled resources separately before publication. A checksum detects changed bytes but cannot identify the publisher.
