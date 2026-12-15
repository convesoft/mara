# Mara

Keep goals, requirements, decisions, and risks in Markdown. Mara checks their links to each other, to code, and to tests. GitHub renders the same files you edit.

## Install Mara 0.4.0

Stable 0.4.0 supports the CLI and Node library only on [Linux x64 and arm64 with glibc 2.35 or later](docs/distribution.mara.md#packages). Use Node 26.1.0 or later. If you have a 0.3.0 project, [back it up before upgrading](docs/migration.mara.md#steps).

```sh
npm view @convesoft/mara dist-tags
```

Once `latest` shows `0.4.0`, run these commands in your npm project.

```sh
npm install --save-dev --save-exact @convesoft/mara@latest
./node_modules/.bin/mara --version
```

The first steps below and their linked examples require stable 0.4.0. Check that the command prints `mara 0.4.0`.

If you started with a release candidate, [review the engineering gate changes](docs/template/readiness.mara.md#upgrade-an-rc-engineering-project). Installing Mara leaves your project rules unchanged.

For a prerelease, use `@convesoft/mara@next` in the install command, check the version against `next`, and follow the installed guide at `node_modules/@convesoft/mara/docs/index.mara.md` instead. For example, `0.4.0-rc.2` creates an engineering project by default and has no lean template.

## First steps

In a project without Mara, create a draft goal with the default [lean template](docs/project.mara.md#initialize-a-project). Use the project executable so an older global installation cannot edit your files.

```sh
./node_modules/.bin/mara project init
./node_modules/.bin/mara schema list
./node_modules/.bin/mara item create goal docs/reviews.mara.md \
	--title 'Review every change' --field status=draft \
	--body 'A second person checks each change before merge.'
./node_modules/.bin/mara get GOAL-REVIEW-EVERY-CHANGE
./node_modules/.bin/mara project validate
```

Open `docs/reviews.mara.md`. The table shows the ID and draft status. Validation should print `valid: 0 errors, 0 warnings`.

[Link a requirement to the goal](docs/authoring/index.mara.md#link-a-requirement-to-a-goal), [write items by hand](docs/format.mara.md), or [set up your agent](docs/agents.mara.md).

## Develop

See the [documentation index](docs/index.mara.md), [Node library](docs/hosts.mara.md#node-library-and-typed-clients), and [browser workspace](docs/hosts.mara.md#browser-workspace). Contributors can find work with `zban list --ready` and follow [AGENTS.md](https://github.com/convesoft/mara/blob/main/AGENTS.md).

[Report a security vulnerability](https://github.com/convesoft/mara/security/policy).

## Licence

MIT or Apache-2.0, at your option. The packages also ship Soufflé, under UPL-1.0, and [Rust dependency notices](docs/distribution.mara.md#packages) in `THIRD-PARTY-LICENSES`.
