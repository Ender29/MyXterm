# AI agents (MCP-001): latency of the agent path, step-3 addendum 7.3

Machine: MacBook Pro, Apple M1 Pro (8 CPU), 16 GB, macOS 26.6.2. Profile `fast` (opt-level 3, no LTO, 16 CGUs);
release builds (fat LTO) not measured yet. Date 2026-12-19, branch feature/mcp-step3b-3.

Run:

    cargo test --profile fast -p myxterm-agent-service --test endpoint -- --ignored --nocapture latency
    cargo test --profile fast -p myxterm-agent-service --test service -- --ignored --nocapture latency

| Span (addendum 7.3) | n | p50 | p95 | max |
|---|---|---|---|---|
| (2) stdin line → card event, real bridge + Unix socket + service, audit write synced to disk | 220 | 3.97 ms | 4.95 ms | 11.6 ms |
| (3) the human's Reject → the agent's answer line (one audit sync) | 220 | 4.02 ms | 4.48 ms | 14.1 ms |
| (4) Approve → result of `true`, including SSH connect and sign-in to the in-process server on loopback (each approved command opens its own connection) | 220 | 19.5 ms | 37.7 ms | 63.6 ms |
| (5) `list_profiles`, first page of 100, a 500-profile grant among 10 000 profiles | 15 | 1.26 ms | 1.51 ms | 1.51 ms |
| (6) idle: one card waiting for 10 s, CPU of the whole test process | 1 | 0.00 s | | |

Notes:
- (2) and (3) are mostly the audit log's `sync_data` (fail closed: nothing is shown or answered before the record is on
  disk). A no-op audit sink was not measured: the writer has no such mode, and adding one only for a benchmark was not
  worth the risk of it reaching a build.
- (4) is dominated by the SSH handshake (key exchange CPU), not MyXterm's own work; reported, not budgeted.
- (6) `ps` resolves 0.01 s: no measurable CPU while a card waits (no polling).
- Not measured yet: (1) bridge process start to the `initialize` answer and (7) memory of idle bridges: they need the
  app binary built with the feature; measured in the PR that starts the service in the app.
- Budgets stay **proposed** until CI measures its own noise: (2) p95 < 20 ms, (3) p95 < 20 ms, (6) 0.
- The human path has a 600 ms arming delay by design; none of these spans is visible next to it.
