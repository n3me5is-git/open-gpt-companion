# Windows builds and releases

## Build a candidate

The default branch is main. Pull requests and pushes to other branches run CI. A push to main or a manual **Windows build** dispatch calls the same CI job with packaging enabled. Builds have read-only repository access. An ordinary branch push never publishes a release. The separately approved first desktop release uses the exact tag `v0.1.13`. Its workflow checks both successful runs against the same source commit, verifies all hashes against the reviewed distribution manifest, then publishes the complete draft. Other tags do not trigger it.

1. Match X.Y.Z across package.json, package-lock.json, src-tauri/Cargo.toml and src-tauri/tauri.conf.json. Include package-lock.json for npm ci. Keep Cargo.lock under source control for reproducible dependency resolution.
2. Open **Actions → Windows build**. Choose a successful main run. Record its numeric run ID and commit SHA.
3. Download and extract **windows-x64** within 14 days. From the extracted folder check the installer before running it.

```powershell
$lines = Get-Content SHA256SUMS.txt
if ($lines.Count -ne 2) { throw 'Expected two packages' }
foreach ($line in $lines) {
  $expected, $file = $line -split '  ', 2
  if ($file -ne [IO.Path]::GetFileName($file) -or
      (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $expected) {
    throw 'Checksum mismatch'
  }
}
```

4. Treat the installer as unsigned unless its signature has been independently verified. Run the [Windows acceptance tests](testing.md). Report unsupported features honestly. Record the installer hash with the test result.

## Publish only with explicit owner confirmation

Configure a GitHub environment named **release** with required reviewers and restrict deployment to main. The workflow's approval checkbox records the operator's statement. Enforcing independent review requires those repository settings.

1. Obtain explicit owner approval for this specific version, tested build and short English changelog. Keep the notes user-facing and omit internal development details.
2. Select **Actions → Publish approved Windows release → Run workflow** on main. Enter the Windows build run ID, a fresh tag such as v0.1.0 and up to 500 characters of release notes. Confirm the approval checkbox only after authorization.
3. The workflow checks the source repository, workflow path, event, successful conclusion and exact main SHA. The publish job downloads the candidate, checks the versioned filename and SHA-256 manifest, rejects an existing tag and publishes the dual-scope installer, portable ZIP and checksum file without rebuilding.
4. Verify the public title, notes, target commit and two packages against their recorded hashes.

If main advances, the artifact expires or a build is replaced, test the new candidate and renew approval. If publishing fails midway, inspect existing tags and draft releases before retrying. Never overwrite an existing version. For a regression, document the affected version and prepare a corrected patch release through the same review process.
