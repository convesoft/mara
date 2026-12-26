---
title: Report the failures that the hosts tests and Soufflé's browser worker hide
status: in-progress
type: bug
tags:
  - slop-audit
created_at: 2026-12-26T12:52:29Z
---

Five places catch every error and go on, so a reader sees another cause, a hang or a pass. Each keeps the one case it tolerates on purpose and reports the rest.

- [ ] `packages/mara-browser/souffle-worker.js`: a failure to collect the output after exit status 0 is a fault of the host that names the file and the cause. Until now validation said that Soufflé wrote no such file. A run that failed or hit a limit keeps its own cause, also when the instance has no filesystem.
- [ ] `crates/mara/tests/hosts/node.rs`: the scan for leftover processes fails on an unexpected error of `/proc` and on a failed `ps`. A process that ended, or that another user owns, stays tolerated.
- [ ] `crates/mara/tests/hosts/node/library/daemon.test.ts`: waiting for the writer's pause retries only while the file is missing. The cleanup releases the daemon before it closes the client, because the client waits for its call and the failure would otherwise never be printed.
- [ ] `crates/mara/tests/hosts/node/support/hosts.ts`: only a missing hash file means a fixture without hashes.
- [ ] `crates/mara/tests/hosts/node/support/library-child.mts`: a call that throws before it returns a promise answers with its error.
- [ ] `daemon.test.ts` starts the daemon without asking first whether it runs, because `mara daemon start` already does nothing then.

## Ground of the product fix

The ground is page text, not an item. The browser limits in `docs/rules/evaluation.mara.md` say: "A worker that cannot be started, a module that cannot be loaded or compiled, and a worker that fails are each a fault of the host for the run." The failure leaves through the existing `{ fault }` reply of the worker, which the case "Soufflé instantiation fails with missing imports" already drives. No input that works today is refused.

Audit findings: npm-01/f11, mara-tests-19/f7, node-host-tests-02/f8, node-host-tests-02/f9, node-host-tests-04/f1, node-host-tests-04/f7.
