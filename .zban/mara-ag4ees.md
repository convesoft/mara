---
title: "macOS arm64: Soufflé build, CI job and native package"
status: todo
type: task
tags:
  - deferred
blocked_by:
  - mara-a4m588
  - mara-4dr2p2
created_at: 2026-11-14T09:57:08Z
---

Add macOS arm64 support in a future release. The maintainer chose to ship Linux first in ADR-KEEP-PLATFORMS-AND-NODE. No release version is set for macOS.

Everything connected to macOS is deferred to this issue on purpose (maintainer's decision, 2026-11-14):

- GitHub is short of macOS runners. A job can wait about 30 minutes for one, which would slow down every pull request.
- The maintainer has no time to check anything on a Mac now.

Until this issue starts:

- No workflow has a macOS job. CI and the release workflow run on Linux (mara-1avrq4 and mara-a3aq0n).
- Keep the platform probes in mara-sqgta5 deferred until a macOS runner is available. The packaging work in mara-a4m588 can finish on Linux.

Tasks:

- [ ] Build the pinned Soufflé for macOS arm64, which was never tried (open question on docs/distribution.mara.md)
- [ ] macOS job in CI and in the release workflow
- [ ] The test suite passes on macOS, including the daemon (runtime directory, file watching) and input discovery
- [ ] Build the native package for macOS arm64 with the CLI, the Node addon and `souffle`. List it in `docs/distribution.mara.md#packages` with its first release version.
- [ ] Before publication, run the install smoke test on macOS arm64 against staged packages in an isolated registry (mara-a4m588). Replace `<version>` with the staged release version. In a clean environment without an external toolchain, run `npx --yes --ignore-scripts @convesoft/mara@<version>` with lifecycle scripts disabled. Exercise the CLI, MCP and daemon, including rule evaluation with the bundled Soufflé.
- [ ] The settled bullet removed from docs/distribution.mara.md
- [ ] The macOS check of REQ-BROWSER-ACCESS-AUTHORIZED: `lsof -a -p <pid> -iTCP -sTCP:LISTEN` lists no listening socket of a daemon started on demand or by plain `mara daemon start`, beside the Linux check in `crates/mara/tests/daemon/browser.rs` (mara-fkkcad)

See REQ-RUN-WITHOUT-TOOLCHAIN, ADR-SCRIPT-FREE-NPM-PACKAGES.

Added from #431:

- [ ] Run the branch of `naming` in `crates/mara/tests/hosts/node.rs:221-244` for systems other than Linux. It lists processes with `ps -A -E -ww -o pid=,command=` and fails the host tests when `ps` fails. It was compiled and run on Linux only, with its `cfg` switched, where `ps` refuses these options.
