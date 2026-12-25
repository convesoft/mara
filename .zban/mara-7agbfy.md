---
title: Directories created through the daemon lose the inherited setgid bit
status: todo
type: bug
tags:
  - slop-audit
created_at: 2026-12-25T15:41:52Z
---

In a checkout that a group shares through setgid directories, a directory that Mara creates through the daemon does not inherit the setgid bit. Files created in it later get the primary group of their author instead of the shared group. With `--no-daemon` the bit is kept.

```sh
mara --no-daemon project init --template lean
mkdir docs && chmod g+s docs
mkdir -m 700 run && export XDG_RUNTIME_DIR=$PWD/run    # a daemon of its own
mara daemon start
mara item create Requirement docs/sub/a.mara.md --title One --body x --field status=draft
stat -c '%a %n' docs docs/sub
mara daemon stop
```

```text
2755 docs
755 docs/sub
```

The same `item create` with `--no-daemon` in a fresh project gives `2755 docs/sub`. The umask was 0022.

Cause: `create_dir` in `crates/mara/src/caller.rs:175-180` calls `restore` for a served request. `restore` at `:141` sets the mode to 0777 less the umask of the client, and this `chmod` clears the bit that the kernel had set.

[The daemon](../docs/daemon.mara.md) says that a directory it creates gets the mode that it gets in direct mode.

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the audit's second check and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`.

- [ ] A directory created through the daemon has the mode that direct mode gives it below a setgid directory
- [ ] A daemon test compares both modes below a setgid directory
