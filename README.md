# Mara

Mara keeps project knowledge (goals, requirements, risks, decisions and the links between them) as typed, validated items inside ordinary Markdown. One file is both the editable source and the documentation GitHub renders. A CLI, an MCP server, a Node library and a browser build read, edit, validate and query it.

## Install the prerelease

The npm dist-tag `next` installs the 0.4.0 prerelease for Linux x64 and arm64 with glibc 2.35 or later. Rule evaluation requires Landlock. Releases after `0.4.0-rc.2` require Node 26.1.0 or later for the CLI and Node library. See [Packages and platforms](docs/distribution.mara.md#01M7BF6GWZ72PGJNA3VQNZMDC8).

`latest` is still 0.3.0 (source at tag `v0.3.0`), which reads the `:::mara` format that v0.4.0 replaces and converts ([migration](docs/migration.mara.md)). For one-off runs, name the version or tag:

```sh
npx -y @convesoft/mara@next --version
npm install --save-dev --save-exact @convesoft/mara@next    # in a project; then npx mara …
```

From `0.4.0-rc.2`, the package carries the documentation of its own version: `node_modules/@convesoft/mara/docs/`, starting at `docs/index.mara.md`. It is also the [Node library](docs/hosts/index.mara.md#01M89K1J6C11NRR3S3X1KXQ5AF), `import { createClient } from "@convesoft/mara"`, and the [browser workspace](docs/hosts/index.mara.md#01M7JQJKGBJ7KQFM9PJV8RK8H7), `import { createWorkspace } from "@convesoft/mara/browser"`.

## First steps

`mara` below is either launcher above; a `mara` on `PATH` may still be 0.3.0.

| To                                  | Run or read                                                                                         |
| ----------------------------------- | --------------------------------------------------------------------------------------------------- |
| Start a project                     | `mara project init` uses [lean](docs/project.mara.md#01M7FVWHVXW71CWC0HJ52NTEQJ) by default. Choose `--template engineering` for [readiness gates](docs/template/readiness.mara.md) or `--template empty` for a schema without types or relations. |
| Convert a 0.3.0 project             | [Migration steps](docs/migration.mara.md#steps)                                                     |
| See the types and relations         | `mara schema list`                                                                                  |
| Add an item                         | `mara item create goal docs/first.mara.md --title 'Review example' --body 'Record the review result.' --field status=draft`, or by hand ([item format](docs/format.mara.md)) |
| Link checks to lean requirements    | Configure [code indexing](docs/code/index.mara.md) to link checks. See [lean enforcement](docs/project.mara.md#01M9R71EW5N84CVDX5ZA6DZG5S) for required checks and waivers. |
| Check the project                   | `mara project validate`                                                                             |
| Find and read items                 | `mara search <query>`, `mara get <ID>`                                                              |
| Give an agent the workflow          | `mara prime`, or the MCP server `mara mcp --project <root>` ([agent guidance](docs/agents.mara.md)) |
| See every operation                 | `mara`                                                                                              |

## Develop

| To                                  | Go to                                                                                                           |
| ----------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Read the specification              | [docs/index.mara.md](docs/index.mara.md)                                                                        |
| Find work                           | `zban list --ready`, or the Markdown issues in `.zban/`: one epic per release slice                             |
| Contribute, as a person or an agent | [AGENTS.md](AGENTS.md)                                                                                          |

## Licence

MIT or Apache-2.0, at your option. The packages also ship Soufflé, under UPL-1.0, and the licences of the crates compiled into them in `THIRD-PARTY-LICENSES`.
