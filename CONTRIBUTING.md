# Contributing

This personal MIT project welcomes forks and pull requests. Ongoing maintenance, issue handling, reviews and merges are not guaranteed.

Start with the Windows setup in the README. Keep changes small and include a reproduction using synthetic content. Test UI changes in English and Italian at compact and desktop widths. Describe focus, monitor DPI and keyboard behavior when changing window management.

Run `npm run check`, `npm test -- --run`, `npm run build` and `cargo test --locked --manifest-path src-tauri/Cargo.toml`. See [testing](docs/testing.md) for Windows checks. Commit the lockfiles with dependency updates.

Keep the remote webviews outside Tauri capabilities. Do not include real account data, private URLs, screenshots of conversations, HTML captures, crash dumps or personal profiles in issues, logs, branches or artifacts.
