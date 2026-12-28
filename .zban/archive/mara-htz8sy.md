---
title: Release mara with dev 0.5.0
status: done
type: task
priority: high
created_at: 2026-12-28T08:36:07Z
closed_at: 2026-12-28T11:20:00Z
---

Goal: release `mara` with `dev release publish` (dev 0.5.0), replacing the custom publish/tag/notes/dist-tags scripts and the `release` block in `nx.json`.

Mara items: `ADR-DISPATCHED-RELEASE`, `ADR-DEV-COMMANDS`.

Approved plan (`convesoft/dev` `dev-922h16`):
- Add `[release]` to root `dev.toml` (`tag = "v{version}"`, `version = { extension = "cargo" }`, `publish = { task = "publish" }`, `assets = ["dist/npm/*.tgz", "dist/npm/SHA256SUMS"]`) and add `packages/mara-npm/dev.toml` with `[task.publish]` (`extension = "npm"`, `args = ["{version}", "../../dist/npm"]`).
- Update `crates/workspace-hack/Cargo.toml` to `version.workspace = true` and update `Cargo.lock`.
- Pin `@convesoft/dev`, `@convesoft/dev-npm` and `@convesoft/dev-cargo` at `0.5.0` in `package.json` and `pnpm-workspace.yaml` with `allowBuilds`, and put `node_modules/.bin` on `PATH` in `.github/actions/setup` (no cache in release jobs).
- Update `.github/workflows/release.yml` and `.github/scripts/release-prepare.sh`: remove `dist_tag`, stop refusing existing tags/npm versions in Prepare, stage verified tarballs and `SHA256SUMS` in `dist/npm`, run `dev release publish --dry-run` in Dry run on `main`, and combine Publish and Tag into Publish running `dev release publish` in `release` environment with `contents: write`.
- Delete `release-attach.sh`, `release-dist-tags.sh`, `release-dry-run.sh`, `release-publish.sh`, `release-tag.sh`, `release-notes.cjs`, `npm-registry.sh`, their tests, and the `release` block of `nx.json`.
- Update `ADR-DISPATCHED-RELEASE` and `docs/distribution.mara.md`.

Tasks:
- [x] Update Mara decisions and docs (`ADR-DISPATCHED-RELEASE`, `docs/distribution.mara.md`)
- [x] Configure `dev.toml`, `packages/mara-npm/dev.toml`, `workspace-hack`, and pinned `dev` 0.5.0 packages
- [x] Update `release.yml`, `release-prepare.sh`, and `packages/mara-npm/tests/`, and remove superseded scripts and `nx.json` release block
- [x] Pass `dev checks`, independent thermo-nuclear-review, merge to `main`, and pass `main` CI
- [x] Pass a dry run of `release.yml` on `main`
- [x] Run the next real prerelease of mara through `dev release publish` (maintainer)

## Progress (Step 1)

- Proof command: `dev checks` (69s, 0/36 Nx cache hit) — 1,107 nextest passed (26 skipped), 0 doctests, 219 Vitest passed (16 files; 60 tests removed with the 7 deleted release scripts and `nx.json` release block).
- Local `dev` verification: `PATH="$PWD/node_modules/.bin:$PATH" dev doctor` passed; `dev release plan --pre rc` plans `0.4.1-rc.5` (tag -> `packages/mara-npm: publish` -> GitHub release); `dev release apply --pre rc` tested in a disposable clone updated `Cargo.toml`, `Cargo.lock`, and the 6 crate `workspace-hack` version pins with `cargo metadata --locked`, `cargo hakari generate --diff`, and `cargo hakari manage-deps --dry-run` all passing.
- Mara verification: `mara project fix`, `mara schema validate`, `mara project validate` (0 errors, 0 warnings); `verification-changes` vs `a02c911a` shows only the approved `ADR-DISPATCHED-RELEASE` change and zero lost checks.
- Approaches ruled out: keeping a separate `dev npm publish --dry-run` step in `Dry run` (unneeded because `publish = { task = "publish" }` runs `dev-npm publish --dry-run` automatically inside `dev release publish --dry-run` on `main`, and running it unconditionally would fail when `main` still holds an already-published version like `0.4.1-rc.4`); leaving `workspace-hack` at `version = "0.1"` (fails `cargo metadata` once `crates/workspace-hack/Cargo.toml` takes `version.workspace = true`).
- Touched Mara IDs: ADR-DISPATCHED-RELEASE.
- Live prerelease proof (`0.4.1-rc.5`, `mara-cpwj1q`): [release run 52281467755](https://github.com/convesoft/mara/actions/runs/52281467755) on `main` commit `7c965d5bf8e45feaf0cf4d9c22276655f8fb5207` reused [dry run 52279868959](https://github.com/convesoft/mara/actions/runs/52279868959), succeeded in `Prepare`, `Publish` (`dev release publish`), and `Registry check` on both `ubuntu-22.04` and `ubuntu-22.04-arm`, tagged `v0.4.1-rc.5` on `7c965d5`, published the [GitHub prerelease](https://github.com/convesoft/mara/releases/tag/v0.4.1-rc.5) with matching npm tarballs, updated `next` to `0.4.1-rc.5` while keeping `latest` on `0.4.0`, and installed cleanly via `npm install @convesoft/mara@0.4.1-rc.5`.
