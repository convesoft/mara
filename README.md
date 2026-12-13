# Mara

Mara keeps project knowledge (goals, requirements, risks, decisions and the links between them) as typed, validated items inside ordinary Markdown. One file is both the editable source and the documentation GitHub renders. A CLI, an MCP server, a Node library and a browser build read, edit, validate and query it.

## Install the prerelease

The npm dist-tag `next` installs the 0.4.0 prerelease for Linux x64 and arm64 with glibc 2.35 or later. Rule evaluation requires Landlock. Releases after `0.4.0-rc.2` require Node 26.1.0 or later for the CLI and Node library. See [Packages and platforms](docs/distribution.mara.md#packages).

`latest` is still 0.3.0 (source at tag `v0.3.0`), which reads the `:::mara` format that v0.4.0 replaces and converts ([migration](docs/migration.mara.md)). For one-off runs, name the version or tag:

```sh
npx -y @convesoft/mara@next --version
npm install --save-dev --save-exact @convesoft/mara@next    # in a project; then npx mara …
```

From `0.4.0-rc.2`, the package carries the documentation of its own version: `node_modules/@convesoft/mara/docs/`, starting at `docs/index.mara.md`. It is also the [Node library](docs/hosts.mara.md#node-library-and-typed-clients), `import { createClient } from "@convesoft/mara"`, and the [browser workspace](docs/hosts.mara.md#browser-workspace), `import { createWorkspace } from "@convesoft/mara/browser"`.

## First steps

`mara` below is either launcher above; a `mara` on `PATH` may still be 0.3.0.

| To                                 | Run or read                                                                                                                                                                                                                                  |
| ---------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Start a project                    | `mara project init` uses [lean](docs/project.mara.md#initialize-a-project) by default. Choose `--template engineering` for [readiness gates](docs/template/readiness.mara.md) or `--template empty` for a schema without types or relations. |
| Convert a 0.3.0 project            | [Migration steps](docs/migration.mara.md#steps)                                                                                                                                                                                              |
| See the types and relations        | `mara schema list`                                                                                                                                                                                                                           |
| Add an item                        | `mara item create goal docs/first.mara.md --title 'Review example' --body 'Record the review result.' --field status=draft`, or by hand ([item format](docs/format.mara.md))                                                                 |
| Link implementation and checks     | [Index code files](docs/code.mara.md#index-code-comments) and [mark the implementation and proof](docs/project.mara.md#ground-a-change-in-a-lean-project).                                                                                   |
| Find the requirements for a change | `mara query view file-grounding --input path=src/` or `mara query view grounding --id REQ-LOGIN` in a lean project                                                                                                                           |
| Inspect checks and waivers         | `mara query view enforcement-map` in a lean project                                                                                                                                                                                          |
| Check the project                  | `mara project validate`                                                                                                                                                                                                                      |
| Find and read items                | `mara search <query>`, `mara get <ID>`                                                                                                                                                                                                       |
| Give an agent the workflow         | `mara prime`, or the MCP server `mara mcp --project <root>` ([agent guidance](docs/agents.mara.md))                                                                                                                                          |
| See every operation                | `mara`                                                                                                                                                                                                                                       |

## Develop

| To                                  | Go to                                                                               |
| ----------------------------------- | ----------------------------------------------------------------------------------- |
| Read the specification              | [docs/index.mara.md](docs/index.mara.md)                                            |
| Find work                           | `zban list --ready`, or the Markdown issues in `.zban/`: one epic per release slice |
| Contribute, as a person or an agent | [AGENTS.md](https://github.com/convesoft/mara/blob/main/AGENTS.md)                  |

## Licence

MIT or Apache-2.0, at your option. The packages also ship Soufflé, under UPL-1.0, and the licences of the crates compiled into them in `THIRD-PARTY-LICENSES`.
