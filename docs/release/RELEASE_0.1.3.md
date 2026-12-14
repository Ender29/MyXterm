# Releasing v0.1.3

A patch release: what users asked for and reported after 0.1.2 (Windows 10 1809 title bar #287, remembered Hosts view,
Files panel and sidebar #212, terminal font picker #311, custom ANSI colours #238, smart Ctrl+C / Ctrl+V #302, close
without asking #227, paste preview #226, middle-click #259, manual session order #228, RDP keep-alive #288, become root
#292 on both SSH engines, selection autoscroll #275, Ctrl+PgUp / Ctrl+PgDn #201, `@` in user names #261), plus VNC in a
MyXterm tab by default (PROTO-004), update checks on by default and the Chocolatey package. Release date 2026-12-14.
Follow `docs/release/RELEASE_0.1.0.md` sections 2 to 6 with these differences.

- The release pull request (`release/0.1.3`) holds `CHANGELOG.md` section `## [0.1.3] - 2026-12-14` (summary, Known
  limitations, every entry that was under Unreleased) and this file. The tag build takes the GitHub release body and
  `latest.json` from that section. The version still comes from the tag (`MYXTERM_VERSION` in `release-build.yml`); the
  crates keep `0.1.0` in `Cargo.toml`, as for 0.1.1 and 0.1.2.
- Other pull requests were held back from `main` from the release PR until the tag: #316 (command history), #317 and
  #318 (SFTP edit), and the VNC follow-ups (#282, #285, #286, #293, #294, #295) are not in 0.1.3.
- The pages pull request (`docs/release-0.1.3-pages`) sets the 0.1.3 section of the release notes page,
  `RELEASE = "v0.1.3"` in `scripts/website/release.py`, the roadmap, the README badge and the news post
  `2026-12-14-myxterm-0-1-3` (7 languages, dated 2026-12-14). Merge it only after the GitHub release is published.
- Candidate: the `preview-<sha>` pre-release that `release-build.yml` publishes for the release PR's merge commit on
  `main` (the same commit is tagged). Smoke test results are in the section below.
- Tag: `git tag -a v0.1.3 origin/main -m "MyXterm 0.1.3"`, push it, watch `release-build.yml`. Packages are named
  `...-v0.1.3.*`; the Store package version is 0.1.399.0.
- Sign: `zsh ~/myxterm-keys/sign-updates.sh v0.1.3`, then publish with `--draft=false --prerelease=false --latest`.
- After publishing: `choco-publish.yml` pushes the Chocolatey package by itself (the release event; it then waits for
  moderation). Homebrew and Scoop follow by themselves (`gh workflow run update-casks.yml -R adramelech/homebrew-tap`
  to start Homebrew now). winget: the first-package pull request (microsoft/winget-pkgs#500542, 0.1.1, still waiting
  for a moderator) is moved to 0.1.3 with `scripts/release/winget.py`. Microsoft Store: `store-submit` runs in the tag
  build; check the certification result. Uptodown (app 1001016321): add the new MSI URL under Files (owner, in a
  browser).

## Smoke test of the candidate (before the tag)

The candidate (the preview build of the release pull request's merge commit) is installed and started on the lab
machines before the tag; the results are recorded here by the pages pull request.

Candidate: `preview-93ca422`, the build of merge commit 93ca422a, which is the commit tagged `v0.1.3`. The files
tested match that pre-release's `SHA256SUMS`. Windows input was real mouse and keyboard events in the console
session; the SSH target was a lab Linux machine, reached with the built-in engine on Windows (host key checked against
the server's fingerprint) and system OpenSSH on Linux. Each terminal check wrote a proof file that was then read back.

| Check | Windows 11 `.msi` | Windows 11 `.zip` | Windows 10 1809 `.msi` | Windows 10 1809 `.zip` | Rocky Linux 9 `.rpm` | macOS |
|---|---|---|---|---|---|---|
| Installs / unpacks, `--self-check` | pass | pass | pass | pass | pass (dnf) | not verified |
| Starts, window appears | pass | pass | pass | pass | pass (Xvfb, no desktop) | not verified |
| Title-bar drag moves the window | pass | pass | pass | pass | n/a (no window manager) | not verified |
| Maximize / restore / minimize by click | not run | pass | pass | pass | n/a | not verified |
| Close button | not run | pass (asks first: live session) | pass (exits) | pass (asks first: live session) | n/a | not verified |
| Settings opens | pass | pass | pass | pass | pass | not verified |
| Local terminal (proof file) | pass | pass | pass | pass | pass | not verified |
| SSH to a lab Linux VM (proof file) | pass | pass | pass | pass | pass | not verified |
| Files panel lists the remote home | pass | pass | pass | pass | pass | not verified |

macOS: the release build's app and `.dmg` were signed with Developer ID, notarized by Apple (Accepted) and stapled
in CI (`sign-macos`, arm64 and x86_64). It was not started by hand.

Also checked by hand on Windows 11 with the built-in engine: become root (#292) with `sudo -i` (a root shell, and
"the remote command ended" after `exit`) and `su -` (the password prompt; Ctrl+C ends it), the paste preview (#226),
Cascadia Mono and custom ANSI colours in a terminal (#311, #238). The news post's screenshots come from this run.

Observations, not blockers: the Files panel shows the listing from when SFTP connected (a file created just before
needs a refresh); a `sessions.toml` parse error banner draws its text above its box; after a forced kill
(`taskkill /f`) on Windows the local PowerShell of an open tab keeps running.

## Not tested by hand (automated tests only)

The custom colours (#238), paste preview (#226), closing without the question (#227), middle-click (#259), Ctrl+C /
Ctrl+V (#302), Ctrl+PgUp / Ctrl+PgDn (#201), selection autoscroll (#275), the remembered sidebar, Files panel and Hosts
view (#212), manual session order (#228), RDP keep-alive (#288), the remote command on the built-in SSH engine (#292),
`@` user names against a real bastion (#261), Ctrl + wheel zoom (#278), sharp text with smoothing off (#277), the font
picker on Windows and Linux, the update notice, VNC on Windows and Linux and VNC through an SSH tunnel (PROTO-004).
