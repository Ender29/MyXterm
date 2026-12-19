# ADR-0016: Built-in MCP server for AI agents (MCP-001): process model, crates, transport, v1 scope

- Status: proposed 2026-12-19; accepted 2026-12-19 after the independent review of revision 2, with every MUST item of
  that review accepted (table at the end). Steps 2 and 3 carry the conditions recorded there.
- Issue: #357
- Design: `docs/design/MCP_SERVER.md` (revision 2, with the revision-3 notes in its section 20). Reviews: revision 1
  (M1–M15, applied in revision 2); revision 2 together with the first draft of this ADR and the v1 implementation
  plan (R2-M1–R2-M12, R2-S1–R2-S18). The review texts are kept outside the repository.

## Context
A user asked for MyXterm to act as a local SSH session broker for AI coding agents (OpenCode first, Claude Code and other
MCP clients the same way): structured command execution and, later, interactive PTY sessions, with per-profile grants,
approval in MyXterm, an audit log and visible agent tabs. The design treats the agent as a same-user process (AT10): any
file, client id or `known_hosts` line can be written by it, so only controls that live in the running app and need a
human hold against it.

## Decision

### 1. Process model and crates
- The **bridge** is `myxterm mcp --client <id>`, a subcommand of the app executable that branches off in `main` before
  any GUI, GPU, logging-to-stdout or update code, like `--proxy-connect`. It speaks MCP on stdio and forwards typed
  frames to the running app. It holds no policy.
- The **agent service** runs inside the app instance that holds the owner lock `agents.lock` (data folder;
  `std::fs::File::try_lock`, released by the OS when the process dies). A second instance never serves.
- New crates, each with typed interfaces and no UI:
  - `crates/agent-policy` (`myxterm-agent-policy`): environment class rules, grants file, pins, in-memory approval
    state (exact-repeat windows, pause, velocity brake, rejection pause, queue caps, connection rate limit), the output
    sanitiser, the head-and-tail capture, the known-secret tripwire and the hash-chained audit log. Synchronous,
    `#![forbid(unsafe_code)]`, fully unit-tested.
  - `crates/mcp` (`myxterm-mcp`): MCP JSON-RPC over stdio, the four v1 tool schemas as compile-time constants, input
    validation into typed requests, the IPC frame codec and messages, the Windows handshake, endpoint naming, the Unix
    control-directory checks and the bridge loop. No tokio in the bridge path (blocking stdio and one socket).
  - `crates/agent-service` (`myxterm-agent-service`): the headless service: endpoint listener, per-connection peer
    checks, request lifecycle, agent SSH connections on `crates/ssh` with pinned host keys, audit writing. It resolves
    no profiles: the app hands it typed resolved profiles from its one resolver, and connections are built from the
    grant's pins (review R2-M3). It talks to
    the UI only through a typed event channel and a decision handle, so every rule is testable without GPUI. (The
    design placed this in `apps/desktop`; a separate crate keeps the app a thin view, as `crates/runon` does for Run on
    N hosts.)
  - `crates/sessions` gains the one environment-class function (`agent_class`) and the user's lab-class marks.
  - `apps/desktop`: the setting, the Agents page, agent tabs, approval cards, the status-bar plate.
- **No MCP SDK crate.** The v1 surface is `initialize`, `ping`, `tools/list`, `tools/call`, progress and
  cancellation notifications. `serde_json` plus a hand-written dispatcher is a few hundred lines that can be read whole;
  an SDK brings a large dependency tree and macros for features v1 does not use. New dependencies are only crates
  already in `Cargo.lock` (`serde_json`, `sha2` 0.11, `hmac` 0.13, `getrandom`, `jiff`, `nix` with `socket`/`user`,
  `windows-sys` 0.52 with pipe and security features). `cargo deny` stays green.

### 2. Transport
- v1 is stdio only between the MCP client and the bridge. Nothing listens on a network address, loopback included.
- Bridge ↔ app: a Unix domain socket in a checked 0700 per-user directory (`$XDG_RUNTIME_DIR/myxterm/` on Linux when
  set, else `<data folder>/run/`), peer uid checked on every connection, no token; on Windows a named pipe
  `\\.\pipe\myxterm-agents-<hash(SID, logon session, data folder)>` with `FILE_FLAG_FIRST_PIPE_INSTANCE`,
  `PIPE_REJECT_REMOTE_CLIENTS`, a user-only DACL, opened by the bridge with `SECURITY_SQOS_PRESENT |
  SECURITY_IDENTIFICATION`, and the transcript-bound HMAC-SHA-256 handshake of design 5.3 with a 256-bit per-client
  token kept only in Windows Credential Manager.
- Frames: `u32` little-endian length, at most 4 MiB, JSON with `deny_unknown_fields` and a protocol version.
- MCP protocol versions offered: `2025-11-25`, `2025-06-18` and `2024-11-05`; the client's version is answered when
  offered, else the newest. `2025-03-26` is **not** offered: it is the one revision whose clients may send JSON-RPC
  batches, and the bridge refuses arrays (`-32600`) to keep one request per line and one answer per id. A client that
  asks for it is answered with `2025-11-25` and decides itself whether to continue.
- Unix socket paths longer than 100 bytes (the data folder of a long user name, a portable copy deep in a tree) fall
  back to a per-user folder in the OS temporary directory, `myxterm-<uid>`, with the same owner/0700/no-symlink checks
  by both sides. Prototype 1 hit exactly this limit with a deep scratch folder.

### 3. Open questions of the design (section 18), resolved with the recommended option
The requester had not answered at the time of writing; the owner granted autonomy. Each answer can be revisited when
real usage arrives, and none of them loosens a security rule.

| # | Question | Decision |
|---|---|---|
| R1 | Hosts | v1: any SSH server with an `exec` channel (Linux, BSD, macOS, Windows OpenSSH), through saved jump chains and proxies. Network devices without `exec` wait for the prompt-aware interactive mode (v3). |
| R2 | Approval load | As designed: every connection and every command carded; exact-repeat windows (identical bytes, 20 runs, 5/15/60 min) on STG and LAB. Auto-allow is v1.1, LAB only. |
| R3 | Interactive needs | v2, after the second review. MyXterm never answers in-shell prompts with a saved secret. The documentation recommends passwordless `sudo` for listed commands on a dedicated agent account, and `sudo -n` in command mode. |
| R4 | Batch approvals | Not in v1. Plan approval (a list of commands approved together) is v3. |
| R5 | Platform | Same machine only in v1 (stdio). Agents in containers, WSL or VMs wait for the loopback HTTP transport (v3, own review). |
| R6 | Output and time | 32 KiB per command by default (1 MiB max), 120 s timeout (600 s max), `wait_s` 25 s by default (55 max), all proposed until prototype 1 (review R2-S2, R2-S3). Long jobs use `command_status`. |
| R7 | Model provider | MyXterm **does not send host addresses by default** (results, `list_profiles`, `via`, and its own error sentences); a grant can show them. This is not privacy: profile names and command output can reveal hosts, and the Agents page says so. Fingerprints never go to the agent. |
| R8 | Audit | Local hash-chained file for LAB and STG. An external sink is a PROD precondition (v2). |
| R9 | Second-review questions (8.4–8.6, hold-output, sink, prototypes) | Deferred to the v2 review, as the design says. Nothing of v2 is built under this ADR. |

### 4. v1 scope (what is built under this ADR)
Command mode only: `list_profiles`, `run_command`, `command_status`, `cancel_command`; LAB and STG profiles of the
built-in SSH engine only; PROD and unset are never grantable, whatever any file says. Everything listed under "v1" in
design section 14, delivered in reviewable steps:

1. **Core** (no user-visible change): `agent-policy`, `mcp` (protocol, IPC codec, handshake, endpoint naming, bridge
   loop), the class function and lab-class marks in `sessions`. Tests for every rule that does not need a socket or a
   host.
2. **Service and bridge**: `agent-service`, owner lock, endpoints, `myxterm mcp`, pinned host keys in `crates/ssh`,
   the agent connection built from the pin, audit writing, integration tests against the in-process russh test server.
   Behind the `agents` cargo feature, off in release builds (review R2-M11).
3. **Desktop**: the master switch (off by default), the Agents page (clients, grants, union view, start-up review,
   audit viewer with Verify), agent tabs with approval cards, the non-hideable status-bar plate, notifications without
   command text or host names, all strings in the seven UI languages.

### 5. Deviations from the design, and why
- **Chain head in a file on every OS in v1** (design 12 wanted the OS secret store where one works). The agent can
  rewrite the head on Windows and Linux anyway, the claim is "detects accidental damage" on every OS, and a Keychain
  item on macOS ad-hoc builds would raise prompts at times an agent chooses (design 16, prototype 8, unverified). The
  file is 0600 in the 0700 audit folder; the Agents page states the claim. The external sink before PROD is unchanged.
- **`agent-service` is its own crate** (see 1).
- **Lab-class marks** are a list in `environments.toml` (`lab_class = [..]`), written only when not empty, that may name
  a defined custom label that is not production-like, or the built-in `lab`, `dev` or `test` word. Any other entry
  (a PROD word, a staging word, a production-like or undefined label) refuses the file whole (review R2-M2). Because the file is writable by the agent, a mark that makes a granted profile's class looser suspends the
  grant (design 7.4); a mark alone grants nothing.

## Consequences
- Off by default; zero cost when off: no socket, no thread, no lock file.
- Any same-user process can act as any paired client (design 2.1); the UI says so and shows the union of all grants.
- The audit log detects accidents, not an agent rewriting it; PROD stays closed until v2's preconditions hold.
- Behaviour with real OpenCode and Claude Code, Windows pipe squatting and two instances is **not verified** until the
  prototypes in design section 15 are run; the user documentation marks the feature as a preview.

## Review of revision 2 (2026-12-19): decisions
Verdict of the review: changes required before step 2 is merged; step 1 may start with R2-M2, R2-M6, R2-M7 and R2-M10
applied. **All twelve MUST items are accepted; none is rejected.** The first draft of this ADR had recorded the
review as held before it was; that was wrong and is corrected above (R2-M1).

| Item | Decision | Step |
|---|---|---|
| R2-M1 ADR honesty; prototypes before freezing the surface | Accepted. Status corrected. Prototype 1 (real clients) runs against the step-1 bridge with a stub service before step 2; its results are recorded in the design. Prototypes 2, 5 and 7 gate exposing the switch in a release (with R2-M11). | 1–3 |
| R2-M2 Undefined tags are PROD; explicit label state | Accepted. `agent_class(tag, LabelState)`; STG needs a built-in non-production word or a defined, not production-like label; anything else is PROD. `EnvClass::looser_than` is an explicit match, no derived order. `lab_class` may name `lab`, `dev`, `test` or a defined non-production-like custom label; any other entry refuses the file whole. | 1 |
| R2-M3 One resolver; connect from the pin | Accepted. `agent-service` resolves nothing: the app passes a typed resolved profile (its existing resolver), the grant pins the resolved specification after defaulting (adds proxy user, auth methods, agent source, default identities, identity fingerprints, legacy switches), and the agent connection is built **from the pin**; the live profile is only compared. `crates/ssh` gets an agent constructor that names every field. | 1 (pin types), 2 |
| R2-M4 Typed host-key pins | Accepted. `HostKeyPin` per hop holding the public key; algorithm offer from the pin; `HostKeyStatus::Pinned`; the three stored-secret rules accept `Known` or `Pinned` (decided with tests); `known_hosts` only refuses and never suspends a grant; a mismatch suspension is never cleared by Confirm. | 2 |
| R2-M5 Stored secrets: exact scope only | Accepted. Agent connections ask the vault with exact scope and PROD destination rules; no external-source, presence-required or keyboard-interactive stored answers in v1; the card names the credential that will be sent; regression test for forged grant plus edited profile. | 2 |
| R2-M6 Tripwire oracle | Accepted. A hit in command text is handled like a hit in output (withheld, client paused) and every refused-before-card request is audited in the same hash-only shape; matching on raw bytes over the whole stream; needles: released secrets and passwords typed in the sign-in card, at least 8 bytes, zeroized; PuTTY key header added. | 1 |
| R2-M7 Output bounds after sanitising | Accepted. The cap applies to sanitised text; the largest legal result is tested to fit a frame; escape-string removal is bounded (line end or 256 bytes); SOS, PM, two-byte ESC and C1 introducers covered; truncation is structural (`head`, `tail`, `omitted_bytes`). | 1 |
| R2-M8 Concurrent bridge, lifecycle, bounds, version skew | Accepted. The bridge answers `initialize`, `ping` and `tools/list` itself, multiplexes calls by id, sees cancellations; requests are bound to their bridge connection; all bounds of the review adopted (stdin line 256 KiB, pre-auth 1 KiB / 5 s, 16 connections / 4 per client, 1 running command per connection, results kept until fetched + 5 min, at most 8); reconnect only on the next call; typed `app_restart_needed`. | 1 (bridge), 2 |
| R2-M9 Result taxonomy | Accepted. `not_started` and `outcome_unknown` added, `failed` dropped; tool errors are results with `isError`, protocol faults are JSON-RPC errors; the exec drain logic is shared with `crates/runon`. | 1 (types), 2 |
| R2-M10 Audit type-state, writer thread, recovery, rate | Accepted. Non-clonable `RequestRecorded` / `DecisionRecorded` tokens required by the card and send paths; `sync_data` on a dedicated writer thread; bounded tail recovery, 256 KiB record cap, torn-line handling; lazy rotation; per-client request rate limit (30 per minute, proposed); no size pruning of files younger than 7 days; Verify says "consistent", never "untampered"; design section 12 updated. | 1 |
| R2-M11 Compile-time gate; per-run permission | Accepted. The service and `myxterm mcp` sit behind the `agents` cargo feature of `apps/desktop`, off by default and in release builds until step 3 and prototypes 2, 5, 7 are recorded; CI builds and tests with it on. After each start every tool answers `review_needed` until the human allows agents for this run on a list of the switch, every client and every grant. | 2, 3 |
| R2-M12 Card focus and arming | Accepted. Chord only with keyboard focus inside the card's pane; click only on a presented card; arming restarts whenever the card becomes presented; the window-activating click never approves; the service also enforces the arming time and the render token; no per-second countdowns. | 3 |

SHOULD items R2-S1–R2-S18 are accepted. Two are scheduled later rather than now: R2-S5 (one shared table of
invisible characters: the table is created in `agent-policy` in step 1; `crates/ssh` and the paste-risk analysis move
to it in step 2) and R2-S14/R2-S15 (WSL and packaged builds are added to the prototype list and to "not verified").
Defaults changed by them: `wait_s` 25 s (R2-S2), `max_output_bytes` 32 KiB (R2-S3), CRLF shown as LF (R2-S4).

## Step 2 as built (2026-12-19)

- `crates/ssh`: pinned mode as R2-M4 asks (`ConnectConfig::pinned_host_keys`, `HostKeyPin` with the key itself,
  algorithm offer from the pin, `HostKeyPinMismatch` before any authentication, known_hosts only refuses,
  `HostKeyStatus::Pinned` accepted by the stored-secret rules, nothing written) and `ConnectConfig::for_agent`, which
  names every field (R2-M3).
- `crates/agent-service`: owner lock, the Unix endpoint (peer uid from the kernel on every connection, 0600 socket in
  the checked 0700 folder, 5 s / 1 KiB handshake, bridge caps, idle close, typed `app_restart_needed` and
  `unknown_client`), the request lifecycle (per-run permission, pairing, pause, rate, grant and pin check before any
  card, tripwire on the command text, duplicates, queue and per-connection limits, request record before the card,
  approval record before connecting, service-side arming, exact-repeat windows, expiry, rejection pause, withdrawal
  when the bridge goes away, kept results) and agent connections built from the pins only, with exact-scope secrets
  (R2-M5), no keyboard-interactive answers from the store, and the tripwire over raw output.
- `myxterm mcp --client <id>` in the app executable, behind the `agents` cargo feature (off by default); CI runs clippy
  on the app with it on.
- **Deferred, recorded here:** the Windows endpoint (named pipe, DACL, SQOS, Credential Manager token). Until it lands
  the bridge on Windows answers `initialize`, `ping` and `tools/list` and every call with `app_not_running`. It is
  built together with prototype 5. The app does not start the service yet: without the approval UI (step 3) nobody
  could approve, so starting it, and the adapters from the app's resolver (`Profiles`) and the vault (`Secrets`), land
  with step 3.
- MCP `notifications/cancelled` of a `run_command` call withdraws the request it created (or cancels its run): the
  agent never got an id to follow up with. For other calls it only ends the wait. A bridge whose stdin ends closes its
  connection, so its pending requests are withdrawn.

## Review of step 2 (2026-12-19)

The independent review of the step-2 code (PR #381) found the pinned-mode SSH change sound and asked for seven MUST
fixes in the service and the endpoint before merge. All accepted and fixed in the same PR:

| Item | Fix |
|---|---|
| M1 lost cancel | The cancel is stored (`send_replace`), so a run that subscribes later sees it; `exec::run` checks it before connecting. A failed approval record ends the request as `not_started` / `audit_unavailable`. Test: cancel right after approving, the host sees no exec. |
| M2 check-then-act | Every phase change happens in one critical section: `Recording → Pending/Connecting`, `Pending → Deciding` (reject) or `Connecting` (approve, token and progress taken in the same step), `Pending → Done` (withdraw), `Connecting → Running` only. `finish` names the phases it accepts. Test: approve after reject is `NotPending`, the audit log has no approval. |
| M3 inert command tripwire | The service keeps the run's released secrets (bounded, zeroised) and checks every command against all of them; each run's output scan uses them too. Released proxy passwords are added as well. Test: a password released for one command is refused in the next. |
| M4 arming | `approval::Arming` per request; `card_presented(id, render)`, `card_hidden(id)`; `decide(id, render, …)` refuses `NotArmed` / `StaleRender`. Test included. |
| M5 MCP cancel left the card | The endpoint keeps call → request id; a cancel withdraws it, also when the id arrives after the cancel. Endpoint test over the socket. |
| M6 card contents | `ApprovalCard` has the grant id, the saved credentials that may be sent (per hop and for the proxy), the proxy, the ProxyCommand, the legacy switches and the render token, all from the request's pin snapshot. |
| M7 blocking writes | One writer thread per connection with a 64-frame queue and a 5 s write timeout; a full queue or a failed write closes the connection; at most 8 calls in flight per connection (`busy` beyond). |

SHOULD items done in the same PR: S1 (`exec::run` takes `DecisionRecorded`; `command_finished` carries its sequence
number), S2 (the slot is reserved before the audit await; one run per connection also enforced at approval, `Busy`),
S3 (pause and suspension end windows and withdraw cards; `set_grants` does that for every removed or changed grant;
approval re-checks client, pause, grant, expiry and suspension), S4 (`command_status` and `cancel_command` are not
behind the pause or the rate limit), S5 (a host-key suspension is never downgraded; `confirm_suspension` takes the
re-pinned profile), S6 (output ceiling → `outcome_unknown` with `limit`; network failures → new `unreachable` code;
a channel closed without exit status on a live connection stays `completed`, as Run on N hosts reports it), S7 (no pin
for a hop in pinned mode is a configuration error, never the normal flow), S8 (`Secrets` gets the use, `SshHop(n)` or
`Proxy`, so the vault adapter can refuse transport-sensitive secrets for a proxy), S9 (at most 8 connections in
handshake, call registered before its task runs and answered once, 64 KiB inbound limit after the handshake), S10 (a
poisoned state lock stops the service), S11 (`secret_released` / `secret_refused` records, credential id and use only;
a secret is sent only after its record is on disk).

Recorded, not changed now:

- S5 persistence: suspensions live in memory. After a restart nothing is sent either (the pin still mismatches and
  suspends again on the next request), but the signal is lost until then. Step 3 persists them with the grants.
- S8 residual risk (threat T3): exact scope names a host string; with a proxy, ProxyCommand or jump host in the pin
  that string does not decide which machine answers. Same weakness as human tabs against a same-user process; the card
  now shows the path. Step 3 decides whether a pin with a ProxyCommand may use stored secrets at all.
- N1 one connection per command: every command signs in again (repeat-window runs included) and re-sends a saved
  password; `ConnectLimiter` and the connection card wait for the persistent agent connection (step 3 or later).
- N5 per-run permission is one switch; step 3 must not load clients or grants after the human allowed the run.
- N6 CI lints the app with the feature; building and testing it, and binary size with and without, come with step 3.
- N7 the owner lock is advisory; prototype 7 covers a second instance after the lock file was removed.
- N9 `unknown_client` is answered before the per-run review; the client list is readable by the agent anyway.

A second, focused pass over the fixes (same day) confirmed M1–M7 fixed, found no new defect and recommended merging. Its four
follow-ups were also done before merge: a panic in a run ends that request as `outcome_unknown` instead of leaving the
connection `busy`; a secret the full needle store can't hold is not released; a failed request record ends the request;
removing or changing a grant, or a host-key suspension, also cancels an approved run that has not finished. Its test
gaps (interleavings forced rather than timed, cancel before the id exists, write-timeout behaviour, a failing audit
writer) are step-3 test work: they need a test hook in the audit writer.

## Step 3 (desktop side): review before code (2026-12-19)

The step-3 UI proposal (`docs/design/MCP_STEP3_UI.md`) was reviewed before any code; all ten MUST and fifteen SHOULD
items were accepted (table in the design, section 6). Decisions that change earlier text:

- Host-key pins come only from keys verified on the wire in human connections during the same run, never from
  `known_hosts` (a file the agent can write and that has no single key per host).
- Agent secret releases use the vault's PROD destination rules; proxy passwords are never released to agents; pins with
  a proxy or ProxyCommand may release SSH-hop passwords (step-2 S8 decided). Non-22 ports need the human's tick in the
  grant until the vault scope can name a port.
- The start-up review is a plate at start, a sheet only on explicit human action; `allow_this_run` takes the digest of
  what the human saw.
- OS notifications are not in v1 of the UI (deviation from design 8.3): with the window inactive, a request expires
  unseen after 10 minutes. Adding them is a condition for removing the `agents` cargo gate.
- The `Service` object lives for the whole app run; the switch stops and re-serves it (through a new review) instead
  of recreating it.
