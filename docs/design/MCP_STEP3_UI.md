# MCP-001 step 3: the desktop side (proposal for review)

Status: proposal, 2026-12-19. Builds on `MCP_SERVER.md` (sections 5.5, 7, 8, 9, 12) and ADR-0016. Steps 1 and 2 are
merged: `crates/agent-policy`, `crates/mcp`, `crates/agent-service` (request lifecycle, endpoint, pinned agent
connections, audit) and `myxterm mcp --client <id>`. Nothing starts the service yet and nothing shows a card.

Everything here is behind the `agents` cargo feature, **off in release builds** until prototypes 2, 5 and 7 are recorded
(review R2-M11). A build without the feature has no switch, no page, no plate and no socket. CI builds and tests the app
with the feature on (review N6).

## 1. What the human sees

### 1.1 Master switch

Settings gets a section **AI agents** with one row: **Allow AI agents to use MyXterm** (off by default) and the line
"Agents can run approved commands on LAB and STG sessions you grant. Every command needs your approval." Turning it on
does not start anything by itself: it opens the start-up review (1.3). Turning it off stops the service at once: open
cards are withdrawn, running commands are cancelled, the socket is removed. The value is saved in `settings.toml`
(`agents_enabled`, default false); a future policy file can lock it off (not in this step).

### 1.2 Status plate

While the switch is on, the status bar shows a plate on its left, next to the DEMO/ADMIN/portable plates, that cannot be
hidden: **AGENTS** (outlined) when idle, **AGENTS · 2 waiting** (filled, warning colour) when cards wait, **AGENTS ·
paused** when every client is paused, **AGENTS · stopped** (error colour) after an audit failure. Clicking it opens
the Agents page. It is announced to screen readers when the waiting count goes from 0 to more.

### 1.3 Per-run permission (start-up review)

Each time the service would start (app start with the switch on, or turning the switch on) a sheet lists what agents
would be able to reach in this run: every paired client, every grant (client, profile, class, expiry), and the union
"Agents together can reach: 3 LAB profiles, 1 STG profile". Buttons: **Allow for this run** and **Not now** (default:
keyboard focus on Not now; no Enter default for Allow). Until Allow, the endpoint answers `review_needed`. The service
compares the snapshot the human saw with its own state (review N5): grants or clients that change between the sheet and
the click make the click fail with "The list changed; review it again".

The sheet is a full-window sheet like the close sheet, but it only appears on explicit human action (turning the switch
on) or at app start before the first frame takes focus elsewhere; it never appears in the middle of typing.

### 1.4 Agents page (a tab, like Tunnels and Run on N)

Sections, top to bottom:
1. **Waiting**: every pending card (client, profile, class plate, first line of the command), each navigates to its
   agent tab. The page never approves (design 8.2).
2. **Clients**: name, client id, paused or not, "reports itself as …" (inert text) for the last connection, buttons
   Pause/Resume, Remove. **Add client…** asks for a name and creates the id; then shows the configuration snippets
   (OpenCode JSON, Claude Code command) with the full executable path and `--client <id>`, each with Copy. Above the
   list: "Any program running as you can use any paired client. Agents together can reach everything granted below."
3. **Grants**: per grant the client, the profiles with class plates, the expiry, and Revoke. **Add grant…** picks a
   client, a profile (or a folder snapshot), an expiry (1 h, 8 h, 24 h, 7 days; default 8 h), and shows the pin that
   will be stored: `user@host:port`, hops, proxy, credential, legacy switches, and each hop's host key fingerprint.
   Only LAB and STG profiles can be picked; PROD ones show why not.
4. **Suspended**: grant, profile, the changes old → new side by side. A non-host-key suspension has **Confirm new
   values** (re-pins from the live profile). A host-key suspension has no Confirm; it says "The host presented a
   different key. Connect to it in a normal tab, check the key, then re-pin" and offers **Re-pin from known hosts**
   only once a human connection has stored the new key.
5. **Audit log**: the folder, the last records (inert text), and **Verify** (runs `audit::verify`, shows the verdict).

### 1.5 Agent tabs and approval cards

Each (client, profile) pair gets one agent tab, opened **in the background** on its first request (never activated,
never focused). Its identity strip is the remote pane's strip with an `AGENT` plate (client name) and `ROOT` when the
pinned user is root. Below it, a read-only log of command blocks: the command, how it was approved (by you / repeat
window), status, exit code, duration, and the capped stdout/stderr the agent received.

A waiting request shows the **approval card** at the bottom of the agent tab, above the log (one card per tab; others
queue behind it with "2 more waiting"). Card, top to bottom:
1. Identity: class plate, `user@host:port`, hops, proxy or ProxyCommand when set, "host key matches the grant".
2. "Run command" and the **exact bytes** in a monospace block, with control, zero-width, bidi and look-alike
   characters made visible (the paste-guard renderer); long text scrolls in the block.
3. "New command on this host" or "Approved 3 times in this grant since MyXterm started".
4. Saved passwords that may be sent ("MyXterm may send the saved password ‘lab-admin’ to tester@host:22"), legacy
   algorithms on.
5. "<client> and its model provider will receive the output."
6. "Agent's description (unverified)", collapsed, below the bytes.
7. The velocity brake line when it applies ("12 approved in the last 5 minutes").

Buttons: **Approve** (click or ⌘/Ctrl+Enter; plain Enter never approves), **Reject** (optional note), **Approve again
for 5 / 15 / 60 min** (LAB and STG), **Reject and pause client**. Buttons show armed state; before arming they are
visibly disabled with the remaining time.

**Presented / hidden** (review M4): the card is *presented* when its agent tab is the active tab, the window is
active (`win_active`) and no full-window sheet, palette or menu covers it; the workspace calls
`Service::card_presented(id, render)` on each transition into that state and `card_hidden(id)` on each transition out
(tab switch, window deactivation, overlay open). The service refuses a decision before the arming delay has passed
since the last presentation, or for an older render.

### 1.6 Attention without stealing focus

- The agent tab title gets a `WAITING` plate with the count; the status plate shows the total.
- An in-app toast "An agent is waiting for approval" with an action **Show** (opens the agent tab only when clicked),
  at most one per client per minute, no command text and no host name.
- **OS notifications are not in this step**: the app has none today, and each platform needs its own integration
  (macOS user-notification permission, Windows toast registration, Linux D-Bus). Recorded as a follow-up; the status
  plate and the tab plate carry the signal meanwhile.
- No sound, no focus change, no window raise.

## 2. Wiring

- **Service lifetime**: started on the UI thread after the first frame when the switch is on: `OwnerLock::try_acquire`
  (a second instance shows "Agents are served by another MyXterm window" on the plate), `AuditWriter` in
  `<data>/agents/audit`, grants and clients from `<data>/agents/grants.toml` and `clients.toml`, `Service::new` on the
  shared `myxterm_sshterm::runtime()`, `server::serve` at `endpoint::default_socket_path(data dir)` (Unix only; on
  Windows the plate says "not available on Windows yet"). Events go to the UI thread through an unbounded channel
  drained by a `cx.spawn` task (the run-on pattern).
- **Profiles adapter** (`Profiles::live` must not block): a `RwLock<HashMap<profile_id, LiveProfile>>` the UI thread
  rebuilds in `sync_safety()` when the store revision, the imported generation or the label set changes. Each entry is
  built by the one resolver (`connect::from_entry` → `SshTarget::builtin`) and converted to a `ProfilePin` by one
  function that destructures `SshTarget` exhaustively; class from `agent_class(tag, LabelState)`.
- **Grant pins**: built by the same conversion, plus each hop's host key read from known_hosts where it is `Known`
  (accepted by the human in a normal tab). A hop with no known key cannot be granted ("Connect once in a normal tab
  to verify its host key").
- **Secrets adapter** (`Secrets::exact_scope_password`, called off the UI thread): `CredentialStore::release_to` with
  `Destination { host, encrypted: used_for != Proxy, prod: false, exact_scope: true }`, then checks the credential's
  username equals `user` (the vault scope has no port: the port check is the pin's own port, which the service already
  enforces through the pin). External password-manager sources and require-presence credentials are refused.
- **Persistence**: grants and clients are TOML in `<data>/agents/`, written atomically by the app (not by the service).
  Suspensions are stored with the grants (review S5). Loosening (repeat windows) stays in memory.

## 3. PR plan

1. **3a**: settings row and status plate (feature-gated), persistence, l10n (7 languages); CI builds and tests the app
   with `--features agents`.
2. **3b**: service start/stop, adapters, start-up review sheet, grants/clients files.
3. **3c**: Agents page (clients, snippets, grants, suspended, audit verify).
4. **3d**: agent tabs, the approval card, presented/hidden reporting, toasts.

Each PR: tests first where practical, all strings via `tr!` in all 7 catalogs (machine drafts marked as such; safety
strings via `tr!(safety, …)`), dark/light/high-contrast, keyboard path, and a check in the real running app.

## 4. Alternatives considered

- **A. One central "Approvals" tab** holding every card instead of a card per agent tab. Simpler (one presented/hidden
  source, one place to look), but it separates the card from the log of what that agent already did on that host, and
  a long queue invites approving in a row. Rejected for v1; the Agents page lists waiting cards and navigates.
- **B. A full-window sheet per request.** Unmissable, but it steals focus from whatever the human was typing (UI_SPEC
  §6) and an agent could time it. Rejected.
- **C. Host keys for pins from a fresh connection at grant time** (the grant editor connects and shows the key).
  Strongest, but needs a connection UI inside the grant editor; v1 reads known_hosts entries the human already
  accepted. Open question below.

## 5. Questions for the reviewer

1. Is "presented = active tab ∧ window active ∧ no full-window overlay" enough, or must the card also be scrolled into
   view / not covered by the in-pane find bar or the toast stack?
2. Start-up review: sheet at app start vs. a passive plate "Agents need your review" that opens it on click. A sheet at
   start interrupts; a plate is easy to ignore, which is fine because nothing runs until Allow.
3. Pins from known_hosts entries the human accepted (C rejected for v1): acceptable, given known_hosts is writable by
   the agent? The grant editor shows the fingerprint; is that enough, or must step 3 do the fresh connection?
4. No OS notifications in this step: acceptable, given the plate and the tab plate?
5. Anything in the card contents or button rules that must change before code.

## 6. Review outcome (2026-12-19): all MUST and SHOULD items accepted

The independent UI review asked for ten changes before code. Each is accepted and replaces the matching text above.

| Item | Decision |
|---|---|
| M1 whole command | Own card renderer: never drops a character, soft-wraps with line numbers, blanks shown (count from 8), invisibles from `agent_policy::text::is_invisible`, every non-ASCII character marked plus "Contains N characters outside ASCII" (no confusable claim). When the block overflows, Approve stays disabled until a human scroll reaches the end. Commands over 4 KiB or 100 lines are refused before the card with a typed error. |
| M2 presented | One predicate: window active ∧ agent tab selected ∧ identity line, whole command viewport and button row inside the pane ∧ nothing painted over them. Computed in one function from the overlay list `render` uses; toasts are never drawn over a card; too small → "Make the window larger to decide". Tested per overlay. Another app's always-on-top window is a recorded limit. |
| M3 card swap | A presented card ended by anything but the human's decision leaves "The agent withdrew the request you were looking at"; the next card opens only with **Show next request**, placed away from Approve. The service pauses a client after more than 3 withdrawals of presented cards in 10 minutes (new `PauseReason`). |
| M4 host-key pins | Pins and re-pins come only from an in-memory per-run registry of host keys verified on the wire in **human** connections (every hop), written by the human SSH path; never from `known_hosts`. A hop not in it: "Connect to this session once in a normal tab in this MyXterm run". |
| M5 secrets | Agent releases use PROD destination rules (`prod: true`), so proxy passwords are never released. One vault function `release_for_agent` reads the record once and refuses presence, external sources, non-password kinds and a missing or different user name. Pins with a proxy or ProxyCommand may release SSH-hop passwords (keys pinned end to end; the card shows the path in full). Port: released only when the pinned port is 22 or the grant carries the human's "may be sent to port N" tick, shown on the card. |
| M6 start-up review | At start a plate `AGENTS · review needed`; the sheet opens from the plate or page, and by itself only right after the human turned the switch on. Rows show the pins as the card would, plus counts of loose items. Allow has the card's arming and key rules. `allow_this_run(digest)` is refused when the service's own digest differs. Files are read once per service start; a file that fails to load is never overwritten and blocks the start. |
| M7 loosening | Confirm, Re-pin, Resume, saving a grant and Allow act on the displayed snapshot in a sheet the human opened; loosening changes in the warning style; agent events never move a control on the page (fixed-height Waiting list, rows appended, no reordering). Confirm keeps the pinned key of hops whose host and port did not change. |
| M8 keyboard | The approve chord works only with focus inside the card's pane and not in the note field; neither Enter nor Space approves; no countdown (one one-shot timer, one repaint); approve-again never on the chord; refused decisions put one line on the card; card content never changes while shown. |
| M9 agent tabs | Own `Tab` variant, appended at the end without changing selection, recency, index shortcuts or tab-bar scroll; at most 8 agent tabs, the rest wait in the Agents page; no splits, docks, workspace save or broadcast; added to the focus-invariant test. |
| M10 stop | **Stop all agents** on the plate menu, in the palette and first on the Agents page. The service gets a human stop and a serve-again that goes through a new review; the `Service` object lives for the whole run so paused clients, counters and needles survive the switch. Both are audited. |

SHOULD items: card wording and fields from the service (S1), one "Approve and allow again…" control, not offered for
non-ASCII or overflowing commands (S2), STG default 1 h and LAB 8 h (S3), plate states with fixed priority and words
first (S4), at most one agents toast updated in place (S5), missing OS notifications recorded as a gate condition
(S6), accessibility claims limited to what the app can do (S7), the profiles adapter builds entries only for granted
profiles (S8), file names per the code and design 12 (`agent_grants.toml`, `agent_clients.toml`, audit in the
session-log folder) with a versioned suspension list (S9), no service in demo, read-only portable or elevated runs
(S10), client names inert next to the id, snippets escaped for JSON and shell (S11), audit hashes-only option, Export,
bounded tail and cancellable Verify that says "consistent" (S12), an agent's failed sign-in never marks a credential
rejected for human tabs (S14), and the step-2 test debts land in 3b (S15).

PR order (S13): **3a** switch, plate, CI building and testing the app with and without the feature (binary size both
ways); **3b** adapters, `release_for_agent`, the wire-seen key registry, service API additions (stop/serve again, digest,
withdrawal pause, card fields), step-2 test debts, no service start; **3c** agent tab and card against a fake event
source with the M1–M3, M8, M9 tests; **3d** service start and stop, start-up review, clients and grants; **3e**
suspended list, audit section, toasts.
