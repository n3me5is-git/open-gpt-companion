# Desktop releases

## Build and test

Keep package.json, package-lock.json, Cargo.toml, Cargo.lock and tauri.conf.json in sync. Push the versioned source to main. The Windows build and Desktop previews workflows must both succeed on that same commit.

Normally each platform builds on its native runner. If Apple Silicon runners are unavailable, include `[apple-cross]` in the build commit message to use an Intel Mac with the aarch64-apple-darwin target. That job verifies the ARM64 executable, ad hoc signature and disk image. It cannot run the ARM64 app. A manual Desktop previews run uses native runners.

Exercise the [acceptance tests](testing.md). Distinguish offline smoke checks from live account and hardware tests. Label experimental packages clearly.

## Publish after explicit owner approval

1. Download the four artifacts. Check the GitHub artifact digests and each SHA256SUMS.txt before signing.
2. Sign the Linux AppImage and both macOS app tarballs with the existing Tauri updater key outside the repository. Keep the key and passphrase private. Verify signatures against the configured public key. Windows uses GitHub release asset digests.
3. Record the source commit and run IDs in `.github/distribution/build.json`. Update latest.json with the release version, HTTPS URLs and signatures, then generate SHA256SUMS.txt in C filename order for all ten packages and latest.json. Write concise English changes in notes.md.
4. Review the distribution changes. The approved tag for this version is `v0.1.15`. Push it only after confirming the version, approval and build provenance. The publish workflow accepts documentation and distribution changes after the build, downloads the exact artifacts again, checks every hash and publishes a complete draft as latest.
5. Check the public release, notes, updater manifest and all asset digests. Never replace a published tag. Use a new patch version for fixes.
