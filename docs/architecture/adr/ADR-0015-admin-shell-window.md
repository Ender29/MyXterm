# ADR-0015: Local shells as administrator run in a separate elevated window, not in a tab

- Status: accepted (2026-12-17)
- Issue: #360
- Design: `docs/design/ADMIN_TAB.md`. An independent security review was held before this decision.

## Context
Users want a local `cmd` / PowerShell with administrator rights without elevating all of MyXterm. Two designs were weighed:

- **A, an elevated tab inside the normal window:** an elevated host process owns the ConPTY and relays bytes to the medium-integrity app.
- **B, a separate elevated window:** the Windows Terminal model.

## Decision
**B.** A separate, minimal elevated program, `myxterm-admin-shell.exe`, shows its own window with local shells only.

- **Why not A:** while an A tab is open, any medium-integrity process of the same user can drive the elevated shell
  by sending input to MyXterm's window (`SendInput`, posted key messages). UIPI does not filter medium → medium. Pipe
  ACLs, PID checks and nonces don't touch that path. Windows Terminal refuses to mix elevated and non-elevated tabs
  for this reason. sudo for Windows defaults to a new window and documents inline mode as the weaker option.
- **What B's elevated program contains:** terminal view + ConPTY only. No saved sessions, vault, SSH, RDP, tunnels,
  updater, importers, plugins or network code is linked in. Nothing is read from the user profile that could load code
  or write a file (no session store, no custom shell paths, no user fonts or themes, no logs). Shells come from a
  fixed list that the elevated program resolves itself.
- **When a consent prompt appears:** only on a direct user gesture ("Open as administrator" in a local session's menu or the
  New-tab menu). Never on restore, presets, paste-to-connect, Run on N or command-line arguments, and never retried
  automatically. `ShellExecuteExW` with verb `runas` runs off the UI thread, and a refusal is reported calmly.
- **Which installs offer it:** only installs whose program folder is not writable by non-administrators (MSI / Program Files). The
  check runs before the launch and again inside the elevated program. Portable and Scoop installs get an explanation
  instead of a prompt, because a DLL planted beside the executable would otherwise run elevated. Disabled in the
  Microsoft Store (MSIX) package until tested there.
- **How it is marked:** ADMIN in the title text, a distinct frame, and the account it runs as (different under
  over-the-shoulder elevation). Separately, the main app marks its local tabs ADMIN whenever their shell's
  token is elevated, including when MyXterm itself was started as administrator. UI_SPEC §5 treats ADMIN as a class at
  least as strict as PROD.
- **What the consent dialog says:** our binaries are not yet code-signed, so it shows "Unknown publisher". The docs say so
  plainly.

## Consequences
- What users asked for ("in a tab") is not delivered literally. The elevated window is the trade for not opening a UAC-bypass channel.
- A may be revisited only:
  - after Authenticode signing;
  - opt-in, off by default and policy-lockable;
  - refused under over-the-shoulder elevation and Windows 11 Administrator protection;
  - with every additional must of the review met.
- Before code depends on them, the Win32 behaviours this relies on are verified on the Windows 10 and 11 lab VMs and recorded: the rights of the `runas` handle, the environment the elevated process inherits, and how Administrator protection presents the token.

## Plan
1. Lab verification of the Win32 behaviours (Dot, lab-win10 and lab-win11).
2. ADMIN marking from the token in the main app, including a MyXterm started as administrator, plus the UI_SPEC §5 class and its tests.
3. `myxterm-admin-shell.exe` (library + thin `main`, no test-mode switch in the shipped binary), the MSI packaging, the
   writable-folder check, the consent-on-gesture launch, and the docs.
Target: 0.1.5 (around the start of January 2027) if step 1 holds.

## Amendment 1 (2026-12-17): what the ADMIN class does in the main app

**Context.** Step 2 marks local tabs ADMIN when their shell's token is elevated, including every tab when MyXterm itself
was started as administrator. The decision above said ADMIN is "at least as strict as PROD". UI_SPEC §5 turns
right-click paste off for PROD. Many Windows administrators run elevated all day. In the same release, #344 adds
right-click copy/paste for exactly these users. Every local tab would then refuse the click they asked for, with no
safety gain beyond the multi-line guard that already exists (Fable, release-0.1.4 review, M3.8 and M8).

**Decision.** An elevated local tab is in the ADMIN class:
- **Always shown:**
  - an `ADMIN` text tag in the identity strip, the tab, the status bar and every confirmation;
  - its own band, distinct from PROD/STAGE/LAB without relying on colour;
  - the account the shell runs as.
- **As for PROD, by default (configurable and policy-lockable like the PROD rows):**
  - multi-line paste is always confirmed;
  - the tab is excluded from broadcast and multi-input unless ticked;
  - close confirms;
  - snippets go through preview.
- **Different from PROD:** mouse and right-click paste follow the user's own setting. It is not turned off. A single-line
  paste into the user's own elevated shell, by the user's explicit click, is the same act as typing it. The multi-line
  guard above still applies.
- **Source of truth:**
  - The mark comes only from the shell process token (`TokenElevation`), read once when the shell starts.
  - It is never taken from a session file, a preset or an import.
  - It cannot be switched off per tab.

**Consequences.** The UI_SPEC §5 table gets an ADMIN column. The ADMIN tests are part of the production-safety release
gate:
- the tag and band are shown;
- multi-line paste is confirmed;
- the tab is excluded from broadcast;
- right-click paste follows the setting;
- a non-elevated tab is never ADMIN.

**Review (Fable, 2026-12-17):** amendment accepted with MUSTs M1–M9. The full review is kept outside git. The binding points, which take precedence over the text above where they differ:
- **Paste rules.** ADMIN uses the strict paste rule: any line break, including a trailing one, or a hidden character means a confirmation, on every paste route (`strict_paste = PROD || ADMIN`). Mouse and right-click paste are refused only for PROD (`mouse_paste_refused = PROD`). Every mouse paste goes through `paste_text`, and the clipboard is read once.
- **Reading the token.** The token is read from the shell's own `CreateProcess` handle, once per shell process. If the read fails, the pane counts as ADMIN.
- **What ADMIN means.** ADMIN means the shell was started elevated. Elevation later inside the shell (sudo, gsudo) is not detected, so the absence of the mark is no guarantee. ADMIN applies to local panes on Windows only.
- **Close confirmation.** For ADMIN this follows the general local-tab rule (confirm when a program other than the shell is running), not "always".
- **MyXterm started elevated.** The app shows "Administrator:" in the window title and a mark in the status bar, plus a one-time non-modal note. The drag-and-drop message filter is never widened; the UIPI limit on dragging from Explorer is documented.
- **Release gate.** Tests T1–T17 of the review are part of the production-safety release gate. Windows code is compiled on CI before the tag.

## Amendment 2 (2026-12-18): step 3 as built (TERM-112, 0.1.4)

Step 3 ships in 0.1.4. These points record how it was built and what it does not cover yet.

- **Program and manifest.** `crates/admin-shell` builds `myxterm-admin-shell.exe`. GPUI embeds its own `asInvoker`
  manifest, so the program can't require elevation in its manifest. It is started with the `runas` verb and refuses to
  show anything unless its own token is elevated. Its first call limits library loads to `System32`
  (`SetDefaultDllDirectories`), and it is linked with `/DEPENDENTLOADFLAG:0x800`.
- **What it links.** `tests/deps.rs` runs `cargo tree` for every shipped target and fails on saved sessions, vault,
  SSH, RDP, VNC, tunnels, updater, file transfer, profile paths, translations or any network crate. GPUI brings Zed's
  `http_client`, `http` and `url`: these are interface types with no transport, and they are allowed. Linux builds
  only a stub, so GPUI's Linux D-Bus stack is not part of it.
- **No profile code.** PowerShell starts with `-NoLogo -NoProfile`. Command Prompt starts with `/D`. Any
  medium-integrity process can write `$PROFILE` and the `HKCU` AutoRun value. The user can still run `. $PROFILE`.
- **Shipping.** Only the MSI carries the program, in `Program Files\MyXterm`. The portable zip never carries it, and
  neither does the MSIX, which is made from that zip. The release workflow checks both. The program is signed in
  `sign-windows` together with the other programs.
- **Offer.** The launcher offers it only when the program beside `myxterm.exe` passes the folder check.
  - Portable, zip and Scoop installs (Scoop global installs included) show an explanation instead.
  - The Microsoft Store package says "not yet".
  - macOS and Linux have no menu entry.
- **Appearance.** The window follows the light or dark appearance. Windows high-contrast mode
  (`SPI_GETHIGHCONTRAST`) is read once at start and selects the high-contrast palette.
- **Known limitations, accepted for 0.1.4:**
  - The window's text is English only: the translations crate is desktop-only, and the language setting lives in the
    user profile.
  - Fallback glyphs come from Windows' system font collection, which includes fonts installed for the user only. The
    fix is a collection of `System32\Fonts` only.
  - PowerShell can still auto-load a module from the user's module folder when a command of that name is typed.
  - The Win32 behaviours of Plan step 1 and the lab tests T14–T17 have not been run yet.
