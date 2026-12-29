# Replay playground for Ripple

This branch replays Mara's history from `d6bcf9d2` (2026-11-21) to `v0.4.1-rc.5` with one fixed set of build settings, so that [Ripple](https://github.com/convesoft/ripple) can be measured on real commits. Never merge it.

It holds all 428 commits of that range. 100 of them change production Rust code in `mara` or `mara-engine` and carry the trailer `Replay: 1` to `Replay: 100`, oldest first. The others only connect them. `Original-commit` names the source of each commit. Every commit has the files of its original plus the settings below.

| Setting | Where | Why |
| --- | --- | --- |
| At most 4 linker threads | `.cargo/config.toml` | On this workspace it cut the CPU time of a rebuild by roughly a third. |
| Line tables only, dependencies at `opt-level = 1` | `[profile.dev]` in `Cargo.toml` | Mara added both late in the range. Here they hold from the start, so no step rebuilds everything because of them. |
| Incremental compilation | Cargo's default | Leave `CARGO_INCREMENTAL` unset. |
| One Soufflé | `playground/souffle` | The last build of the range serves every step, from the per-user cache. It saves a compilation and keeps Ripple's baseline valid when Mara's patch changes. |
| `diagnostic_memory` can list its tests | `crates/mara-engine/tests/diagnostic_memory.rs` | Mara moved to nextest at step 10. Without this, nextest and Ripple fail on the steps before. |
| Tests pass their coverage file on to the `mara` they start | `crates/mara/tests` | Mara added this in `2dc682a9`, late in the range. Without it, no collection succeeds before that commit. |
| The same commands | `dev.toml` | Mara got its `dev.toml` files near the end of the range. This one replaces them, so `dev` works alike at every commit. |
| Ripple's inputs and rules | `[workspace.metadata.ripple]` in `Cargo.toml` | Rules name `mara::hosts` and `docs-checks` only in commits that have them. |

## Use

`dev list` prints the commands. They need [`dev`](https://github.com/convesoft/dev) 0.5.1 or later, cargo-nextest, and `cargo-ripple` on `PATH`, which `dev doctor` checks.

```sh
dev step 42 before    # the state before step 42, with the Soufflé that the tests need
dev baseline          # collect --full
dev step 42
dev select            # what Ripple would run, as JSON
dev test --variant affected
dev test              # the whole suite, to find what a selection missed
```

- Stay in one worktree and step through the commits there. Cargo then rebuilds only what a step changes.
- `dev worktree 42 DIR` adds a worktree at the state before step 42 with a copy of this worktree's `target/`: Cargo's builds, Soufflé and Ripple's baseline. `dev setup` does the same in a worktree made in another way, from the first worktree of the playground that has builds. Both share the disk blocks where the file system can, and copy nothing from a worktree in which Cargo builds.
- Ripple's own coverage build is not copied. Ripple names its directory after the path of the worktree, so it could not find the copy. `dev select` and `dev test --variant affected` do not need it, a new baseline does.
- Use `dev check` where a step needs no tests.
- `dev baseline --variant diff` refreshes a baseline.
- `Cargo.lock` changes within the range. Ripple then asks for a new full collection, as it would in Mara.
- The commands leave out `mara::performance`, because coverage distorts its timings, and `mara::hosts`, because it needs the Node addon and the browser package.

## Change a setting

Copy `playground/` and `dev.toml` to a directory outside the checkout and edit them there. Then run its `playground/generate BRANCH` from this repository to write the whole replay to a new branch. It refuses a branch that exists. Do not commit a change on top: only the last commit would have it.
