# Run a local shell as administrator in one tab (Windows) — design proposal

Issue: #360. Status: **decided: Option B, see ADR-0015.** Option A below is kept for the record; it was rejected after the security review. Author: Claude (implementer).

## Problem
Users coming from MobaXterm want a local `cmd` / PowerShell tab with administrator rights, without running all of MyXterm
elevated. Today the only way is to start MyXterm itself with "Run as administrator", which elevates every tab,
every SSH/RDP helper and the vault, and is worse for security than one elevated tab.

## Constraints (CLAUDE.md, UI_SPEC §5)
- MyXterm never elevates silently. Every elevation is the normal Windows UAC prompt, every time a tab opens. Nothing is cached.
- Elevation only for **local shell** sessions, never SSH, RDP or other helpers.
- The elevated tab must be impossible to miss: an ADMIN mark on the tab, in the identity strip and in the window title while it is focused.
- One tab's crash or close never leaves an orphan elevated process.
- The hot path stays as it is: bytes go from the PTY through the VT parser to the grid. An extra pipe hop is allowed, but no JSON and no per-byte allocation.
- Structured process arguments only, no shell interpolation.

## How local shells run today
`crates/terminal` spawns the shell through `alacritty_terminal::tty` (ConPTY on Windows) in MyXterm's own process.
A non-elevated (medium integrity) process cannot create an elevated child inside its own ConPTY, so an elevated
shell needs an elevated process that owns the ConPTY.

## Option A (proposed): an elevated PTY host per tab
1. The user opens a local session with **Run as administrator** ticked (per session, off by default), or uses
   "Open as administrator" in the tab or session menu.
2. MyXterm creates a named pipe `\\.\pipe\myxterm-admin-<128-bit random>`:
   - `FILE_FLAG_FIRST_PIPE_INSTANCE`, so a squatter's earlier instance makes creation fail and the tab refuses;
   - `PIPE_REJECT_REMOTE_CLIENTS`;
   - a DACL that grants only the current user's SID plus `SYSTEM`, and only with a high mandatory label. The goal is that only an elevated process of the same user can connect. Fable: verify this is achievable and meaningful.
3. MyXterm starts `MyXterm.exe --admin-pty-host --pipe <name> --parent-pid <pid> --token <256-bit nonce, hex>` via
   `ShellExecuteExW` with verb `runas`. This shows the UAC prompt. Our binaries are not code-signed yet, so the prompt says "Unknown publisher". The nonce
   is also kept in MyXterm's memory. The command line is visible to processes of the same user, so the nonce alone
   proves nothing and is only one layer.
4. The host (elevated):
   - checks with `GetNamedPipeServerProcessId` that the pipe server is the `--parent-pid` process and that this process is a `MyXterm.exe` with the same image path as the host itself;
   - sends the nonce;
   - creates a ConPTY and starts the shell (the program and arguments from the session, sent over the pipe as a structured frame, never a command line string);
   - relays bytes: pipe ↔ ConPTY. It also handles resize and exit-code frames, with length-prefixed binary framing and bounded buffers;
   - exits when the pipe closes, when the parent process handle signals (it waits on its own handle to the parent), or when the shell exits.
5. MyXterm:
   - checks `GetNamedPipeClientProcessId` against the process ID it got from `ShellExecuteExW`;
   - checks that the client's token is elevated (`TokenElevation`) and has the same user SID;
   - checks the nonce, and only then attaches the pipe to the terminal I/O loop (instead of a local ConPTY).
6. Closing the tab closes the pipe, and the host terminates the shell's process tree. The host puts the shell into its own job object with
   `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. This is a job created by the elevated host itself, because MyXterm cannot assign a job to an elevated process.
7. UI: a red **ADMIN** chip on the tab, in the identity strip and in the window title. The first time, a sentence explains it: "This tab runs with
   administrator rights. Anything that can control MyXterm can type into it." The tab can't be duplicated without a new UAC prompt.
   Broadcast/multi-input never includes an ADMIN tab unless ticked per tab, and output logs of ADMIN tabs say so in their header.

**Note after review:** the pipe checks above are hygiene, not a mitigation. Nothing in A stops a same-user medium process from driving the elevated shell through MyXterm's window (`SendInput`, posted key messages; UIPI does not filter medium → medium). **Known residual risk:** after elevation, a medium-integrity process (MyXterm)
controls an elevated shell. Any malware already running as the user can inject into MyXterm, or send it input, and drive
that shell. That is a UAC-bypass channel for as long as the tab is open. Microsoft's `sudo` for Windows documents the same risk for its
"inline" mode. Windows Terminal refuses to mix elevated and non-elevated tabs in one window for this reason.

## Option B: a separate elevated MyXterm window (the Windows Terminal model)
`MyXterm.exe --elevated-window --open <session-id>` via `runas`. A whole elevated MyXterm process, with a red ADMIN
title bar, in which every tab is elevated. There is no cross-integrity channel, so it has none of A's residual risk.
- Costs:
  - two MyXterm processes share the data folder (the sessions file and settings need a multi-instance-safe writer, or the elevated window opens read-only);
  - the vault must be unlocked again in the elevated process;
  - it is not "in a tab", which is what users asked for.
- Mitigation for the data-folder issue: the elevated window is a **local-shells-only** mode. It shows no saved remote sessions, no vault and no SSH or RDP, and it writes nothing to the sessions file.

## Option C: Windows' built-in `sudo` (Windows 11 24H2+)
Run `sudo.exe <shell>` in a normal tab. It depends on the user having enabled sudo and on its mode (inline / new window /
input closed). It does not exist on Windows 10 or older Windows 11. It is the same trust model as A when inline. It could be offered as "use sudo if
enabled", but it can't be the only path.

## Proposal
Ship **A**, opt-in per session, with the mitigations above and the explicit risk sentence. Rationale: it is what users ask for,
MobaXterm users already accept it, and every mitigation that is possible on Windows is applied. If Fable judges A's residual
risk unacceptable for a security-first product, ship **B** (local-shells-only elevated window) instead.

## Tests
- **Unit:** the framing codec (bounded, rejects oversize and garbage); host argument parsing; the order of pipe-name randomness and checks
  (refuse on PID mismatch, non-elevated client, wrong nonce, second instance).
- **Windows CI:** the host side can be tested without UAC by running the host **non-elevated** in a test mode that skips only
  the elevation check, then asserting that relaying, resize, exit codes and kill-on-close work. The real UAC path: Dot on lab-win11 (manual).
- **Security test:** a second process connecting to the pipe is refused. A pre-created pipe with the same name makes the tab refuse.

## Questions for Fable
1. Is A acceptable at all for a product whose priority #1 is security? If yes, which mitigations are missing? If no, is B enough?
2. Can the pipe DACL plus the integrity label actually prevent a medium-integrity same-user process from connecting? Or does the PID/elevation check after
   connecting carry all the weight?
3. Should the nonce stay out of the command line? For example, the host could create the pipe and MyXterm connect to it, reversing roles.
4. Process-tree cleanup when MyXterm is killed (Task Manager): is the host waiting on the parent handle enough?
5. Anything in UI_SPEC §5 (production safety) that an ADMIN tab must also do: confirmation on paste, multi-input exclusion, logging?
