# Chocolatey (community repository)

Users install with `choco install myxterm` and update with `choco upgrade myxterm`. Package id `myxterm`, page
https://community.chocolatey.org/packages/myxterm (exists once the first version is approved).

## What the package is

- Source: `packaging/chocolatey/` (`myxterm.nuspec`, `tools/chocolateyinstall.ps1`, `tools/chocolateyuninstall.ps1`).
- **No binaries inside.** The install script downloads the official MSI
  (`myxterm-windows-x86_64-v<version>.msi`) from the GitHub release and checks it against the SHA-256 in that release's
  `SHA256SUMS`, then runs it with `/qn /norestart` (per-machine, `C:\Program Files\MyXterm`, see
  `WINDOWS_INSTALLER.md`). Because nothing is embedded, no `VERIFICATION.txt` or `LICENSE.txt` is needed.
- Uninstall runs `msiexec /x <product code>` through Chocolatey; the user's settings and sessions stay
  (`WINDOWS_INSTALLER.md`, "Uninstall keeps your data").
- The files in the repository always describe a real release (the current one). `scripts/release/chocolatey-prepare.ps1`
  rewrites the version, release-notes link, MSI URL and checksum for the release being packaged; nobody edits them by
  hand per release.

## How a version gets published

`.github/workflows/choco-publish.yml`, on a `windows-latest` runner: fill version and checksum → `choco pack` → check
the package holds only the two scripts → `choco install myxterm --source <the local .nupkg folder>` → check the
Installed apps entry, `myxterm.exe` and the Start menu shortcut → `choco uninstall myxterm` → check all of it is gone
→ `choco push --source https://push.chocolatey.org/`. The push never happens if any check before it fails.

| Trigger | Release packaged | Pushed? |
|---|---|---|
| A release is **published** (`gh release edit --draft=false` or the web UI) | that tag | yes, unless it is a pre-release |
| **Manual run** (Actions › choco-publish › Run workflow) | the `tag` you type, packaged with the files of the branch you start it on | only if `push` is ticked |
| **Pull request** touching the package, its script or the workflow | the latest published release | never |

**First version (v0.1.2):** its tag was cut before the package existed, so the release event cannot package it. After
`CHOCO_API_KEY` is set, start it by hand from `main`:

```bash
gh workflow run choco-publish.yml -R adramelech/MyXterm --ref main -f tag=v0.1.2 -f push=true
```

Every later `v*` release is pushed by itself when it is published.

## The API key (owner, once)

1. Sign in at https://community.chocolatey.org (the account must have a verified email address).
2. Open **Account** (your user name, top right) › **API Keys**, and copy the key (or generate one).
3. In GitHub: repository **Settings › Secrets and variables › Actions › New repository secret**, name
   `CHOCO_API_KEY`, paste the key. Or, without the key ever being shown in a terminal:

   ```bash
   gh secret set CHOCO_API_KEY -R adramelech/MyXterm
   ```

   (`gh` asks for the value and reads it from the keyboard.)

Without the secret the workflow still packs and tests, then skips the push with a notice; the release is never
blocked. Only the push step receives the key, and only on a release or a manual run with `push` ticked (never on pull
requests). If the key leaks: regenerate it on the same API Keys page and set the secret again.

The nuspec's `<owners>` is `adramelech`; if the Chocolatey user name is different, change it to that name.

## Moderation: every version is checked by a person

Each pushed version goes through Chocolatey's automatic checks (validator, verifier: a real install/uninstall in a VM,
and a VirusTotal scan) and then **human moderation**. Until a moderator approves it, the version is not offered to
users; the first version of a new package usually takes longest (days, sometimes a few weeks). Messages from the
validator, verifier and moderators arrive by email to the Chocolatey account and appear on the package page; a
version that needs changes is fixed in `packaging/chocolatey/` and pushed again as a new run (the same version number
can be re-pushed while it is still unapproved; an approved version can never be replaced, only followed by a newer one).

Checking where a version stands: https://community.chocolatey.org/packages/myxterm/<version> (shows "waiting for
moderation", "approved" or the reviewer's comments).

## Not covered

- 32-bit Windows (there is no 32-bit build; Chocolatey reports that the package needs 64-bit Windows).
- Pre-releases are packaged and tested on publish but not pushed; push one by hand only on purpose.
- The MSI is not Authenticode-signed yet (`SIGNING.md`); the SHA-256 check is the package's integrity guarantee.
