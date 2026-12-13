---
title: What users asked for since 0.1.2, and what we did
slug: user-requests-after-0-1-2
publish: 2026-12-13
kind: announcement
summary: Since 0.1.2 you asked for fonts, sharper text, zoom and VNC. Here is what is in main for 0.1.3, what is in progress, what is planned, and what is untested.
---

[0.1.2](/news/myxterm-0-1-2-mouse-and-jump-hosts) came out on 12 December. Since then you have kept writing on GitHub and on Habr. Thank you. This is where each request stands on 13 December 2026. **0.1.3 is not released yet.** Everything under "Added" is in `main` only.

## Added

- **Terminal font, size and colours** ([#225](https://github.com/adramelech/MyXterm/issues/225), fonts part of [#212](https://github.com/adramelech/MyXterm/issues/212), [PR #276](https://github.com/adramelech/MyXterm/pull/276)). Settings > Terminal has a font picker, a default font size and a colour scheme that no longer follows the app theme: Automatic, Night, Day, Night HC, and two new ones, Slate and Sand.
- **Zoom with Ctrl and the mouse wheel** ([#278](https://github.com/adramelech/MyXterm/issues/278), [PR #283](https://github.com/adramelech/MyXterm/pull/283)), on every OS.
- **Update checks are on by default** ([PR #274](https://github.com/adramelech/MyXterm/pull/274)). The metadata is signed, nothing identifies you, and you can turn it off. An update never restarts the app over live sessions.
- **VNC in a MyXterm tab, also through an SSH tunnel** ([PR #268](https://github.com/adramelech/MyXterm/pull/268)). Clipboard and a saved password for VNC are still to come.

## Fixed

- **Sharper text on Windows** ([#277](https://github.com/adramelech/MyXterm/issues/277), [PR #283](https://github.com/adramelech/MyXterm/pull/283)). With font smoothing off, text was soft. It is now drawn without blur, and terminal cells sit on whole pixels on every OS. Also in `main` only.

## In progress

Fixes are written; the pull requests are open and being tested.

- The window could not be moved when the command bar is hidden ([PR #284](https://github.com/adramelech/MyXterm/pull/284), reported on Habr).
- On Windows 10 1809 the window could not be dragged and lost focus ([#287](https://github.com/adramelech/MyXterm/issues/287), [PR #290](https://github.com/adramelech/MyXterm/pull/290)).
- Selecting text longer than one screen, and Shift+click to extend the selection ([#275](https://github.com/adramelech/MyXterm/issues/275), [PR #291](https://github.com/adramelech/MyXterm/pull/291)).
- SSH user names with an at sign, such as `a@b.com` ([#261](https://github.com/adramelech/MyXterm/issues/261)).
- The Files list or grid view is remembered, and the SFTP panel stops reopening every time ([#212](https://github.com/adramelech/MyXterm/issues/212)).
- A setting so Ctrl+PgUp and Ctrl+PgDn reach vim instead of switching tabs ([#201](https://github.com/adramelech/MyXterm/issues/201)).

## Planned

No dates yet. See the [roadmap](/roadmap).

- Login steps after SSH login: become root with `su -` or `sudo -i`, with the password from the OS keychain and never in the sessions file ([#292](https://github.com/adramelech/MyXterm/issues/292)).
- RDP keep-alive, so the remote machine does not lock when idle ([#288](https://github.com/adramelech/MyXterm/issues/288)).
- Edit a remote file from the Files panel in an external editor ([#270](https://github.com/adramelech/MyXterm/issues/270)).
- Open a connection in a new tab with a middle-click ([#259](https://github.com/adramelech/MyXterm/issues/259)).
- An ANSI palette ([#238](https://github.com/adramelech/MyXterm/issues/238)).
- A manual order of sessions ([#228](https://github.com/adramelech/MyXterm/issues/228)).
- An option to skip the close confirmation ([#227](https://github.com/adramelech/MyXterm/issues/227)).
- The clipboard text shown before a multi-line paste ([#226](https://github.com/adramelech/MyXterm/issues/226)).
- Drag a tab into the current one to see both side by side, as in Termius ([#213](https://github.com/adramelech/MyXterm/issues/213)).
- Logging all commands ([#202](https://github.com/adramelech/MyXterm/issues/202)).
- Full key rebinding in Settings ([#201](https://github.com/adramelech/MyXterm/issues/201)).

Mobile apps for iOS and Android come after the desktop app is stable and complete.

## Waiting for you

Three 0.1.2 fixes need a word from the people who reported them: SSH password sign-in ([#208](https://github.com/adramelech/MyXterm/issues/208)), COM port freezes ([#217](https://github.com/adramelech/MyXterm/issues/217)) and the window on small screens ([#221](https://github.com/adramelech/MyXterm/issues/221)). Does 0.1.2 work for you now? A short comment on the issue is enough.

## Not tested yet

Most 0.1.3 items are covered by automated tests only. We test by hand on Windows and Linux before the release. Until then, treat them as untested.

## Tell us

Something wrong or missing? [Open an issue](https://github.com/adramelech/MyXterm/issues) or start a [GitHub Discussion](https://github.com/adramelech/MyXterm/discussions). We usually fix things within hours to days.
