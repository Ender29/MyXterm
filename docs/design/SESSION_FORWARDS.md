# Per-session port forwards (issue #335, phase 1)

Status: design for 0.1.4, phase 1. Binding review conditions: Fable M6 (`FABLE_PLAN_REVIEW_2026-12-17`), conditions 1 to 8.
The Tunnels tool (TUN-001) stays as it is. This adds forwards that belong to one saved SSH session and run over that
session's own connection while its terminal is open.

## Model (crates/sessions)

`SshOptions.forwards: Vec<SessionForward>`, written only when not empty (`skip_serializing_if`). Files without the
field load unchanged, and an untouched session round-trips byte for byte. A 0.1.3 build refuses a file that contains
forwards (`deny_unknown_fields`); the release notes say so.

```
SessionForward { kind: local | remote | dynamic,
                 bind: String,            // "localhost" or an IP literal; never a host name; default 127.0.0.1
                 port: u16,               // listen port (1-65535)
                 to_host: String, to_port: u16,   // not for dynamic
                 network: bool }          // "Allow connections from the network"; written only when true
```

Validation is shared by the editor and the connect path:
- Bind is `localhost` or an IP literal.
- `to_host` is a host name or IP. It is never `-…`, and contains no spaces or control characters.
- At most **16 rules per session**.
- A non-loopback bind without `network` is refused with the Tunnels tool's wording (M6.1).
- For a remote forward, the listen side is the server. `network` there means a bind that is not loopback on the
  server, and the server's `GatewayPorts` setting has the last word.

## Network consent is per machine (M6.3)

`network = true` in a session file is not enough to open a network listener. The rule also needs a consent record on
this machine: `forward-consent.toml` in MyXterm's config directory, holding (session id, kind, bind, port) per rule.
Only the session editor on this machine writes it, when the user ticks the box.

As a result, an imported, shared or restored file never opens a LAN listener by itself. Such a rule starts
loopback-only. If its bind isn't loopback, it does not start, and the pane says:
"Network listening for :8080 was set on another computer. Turn it on in Edit session > Forwards on this one."

## Engines (M6.4, stated in the editor)

- **Built-in engine:** local (`-L`) and dynamic (`-D`, SOCKS5 CONNECT with no authentication; SOCKS4 is refused)
  forwards run over the pane's own `Connection` (`forward_local`, and a new `forward_dynamic`). Remote (`-R`) uses
  `tcpip-forward` plus an inbound gate that admits only `forwarded-tcpip` channels for the ports this pane asked for.
  Any other server-opened channel is still refused.
  - The tab menu lists every rule with its live state: "listening on 127.0.0.1:8080", "failed: address in use", or
    "waiting for PROD confirmation".
- **System OpenSSH:**
  - The owner pane's `ssh` gets structured `-L bind:port:host:hostport`, `-R …` and `-D bind:port` arguments, plus
    `-o ExitOnForwardFailure=no`, so a failed bind is ssh's warning in the terminal and never ends it.
  - OpenSSH does not report which listeners came up. The tab menu therefore lists the rules as "requested (system
    OpenSSH)" with no live state, and the editor says this under the table.
  - The Files connection's arguments (`shared_options`) never carry forwards.

## One owner (M6.5)

The workspace keeps `forward_owner: session id → pane`.
- The first pane of a session with forwards owns them.
- A second tab or a split of the same session runs no forwards. Its tab menu says "Forwarded by tab «name»". No
  error is raised and nothing binds twice.
- The Files connection never owns forwards.
- When the owner pane closes, its forwards stop and ownership is released. The next pane opened for the session
  takes it. Nothing moves to an already open pane by itself.

## Bounds and failure (M6.6)

- 16 rules per session.
- 64 concurrent connections per rule (`LocalForward::max_connections`, and the same cap for SOCKS and remote).
- Starting a rule never blocks the terminal. A failed rule (bind error, server refusal, PROD not confirmed) becomes
  a pane note (`Warn`) and a tab-menu state. It never ends the terminal and is not retried in a loop. A reconnect of
  the pane starts the rules again.

## Visible state (M6.2)

The identity strip shows a non-hideable WARN plate, **`LAN :8080`**, while a network listener of the pane is up, and
`LAN ×3` when there are several. The tooltip lists the binds.
- On the built-in engine the plate follows the live state.
- On system OpenSSH it shows while the owner's terminal runs with such a rule. The tooltip says "requested".
- Forwards that listen only on loopback get no plate; they appear in the tab menu.

## PROD (M6.7): confirm once per app run

When a PROD session's owner pane connects with a network-bind rule:
- Loopback rules start at once.
- Network rules wait, and the pane shows a note with **Allow network listeners** and **Keep them off**.
- Allow is remembered for that session until the app quits. Keep them off leaves those rules stopped for this
  connection.
- On system OpenSSH the network rules are left out of the arguments until allowed. After Allow they apply from the
  next connection of the session (the note says so).

The confirmation is recorded in `docs/reviews/FABLE_COLLABORATION.md` with the release.

## Firewall (M6.8)

MyXterm never adds a firewall rule. On Windows the first network bind may raise the system firewall prompt; that is
the user's decision.

## Not in phase 1

- Live state for system OpenSSH.
- Moving ownership to an open pane.
- SOCKS4/SOCKS5 authentication.
- `-R` to a dynamic (SOCKS) target.
- Unix-socket forwards.
