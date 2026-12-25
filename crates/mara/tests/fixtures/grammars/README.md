# Grammar fixtures

Files of tree-sitter grammars for the [grammar tests](../../code/grammar.rs). Each `.wasm` is the unchanged release asset, except Apex's, which its project publishes without a release, and Lean's, which Mara builds because that grammar has no release. Each `tags.scm` is `queries/tags.scm` from the release's `tree-sitter-<language>.tar.gz`. A directory without a `tags.scm` is of a grammar that has none or lacks declarations, and the tests take [Mara's own](../../../../../queries). [The table of fixture grammars](../../support/grammars.rs) gives each one's version, file, tags query and comment prefixes. Each directory keeps the grammar's licence as `LICENSE`: BSD-3-Clause for PostgreSQL, MIT for the others.

| File | Source | SHA-256 |
| --- | --- | --- |
| `css/tree-sitter-css.wasm` | <https://github.com/tree-sitter/tree-sitter-css/releases/tag/v0.25.0>, whose `tree-sitter-css.tar.gz` holds no `queries/tags.scm` | `8a23977fe271357cce6f254ef88c9bebf3854602d8046605aef6a45c02135c59` |
| `rust/tree-sitter-rust.wasm` | <https://github.com/tree-sitter/tree-sitter-rust/releases/tag/v0.24.2> | `24c89bd9252255e4aebbcbd7d2d308bd92c86dd95a130fdc80efa49577b8d738` |
| `rust/tags.scm` | same release, `tree-sitter-rust.tar.gz` (SHA-256 `953d7a7122cc004d3ad516ae193dde408e633c2da59356ba67e713f3e52d73fc`) | `f22867fdebde5cb091861c08d34690dc2540f4318068bf81be9f6b0d348ab8c1` |
| `python/tree-sitter-python.wasm` | <https://github.com/tree-sitter/tree-sitter-python/releases/tag/v0.25.0> | `16108b50df4ee9a30168794252ab55e7c93bfc5765d7fa0aa3e335752c515f47` |
| `python/tags.scm` | same release, `tree-sitter-python.tar.gz` (SHA-256 `7bce887eb2f33e94bf74a69645cf5138d4096720e54fd3269a6124c06b93c584`) | `d0f3e577878167bfabc30e526e497bce58d1699b9bcabf8ab3a50698efb5ca3e` |
| `html/tree-sitter-html.wasm` | <https://github.com/tree-sitter/tree-sitter-html/releases/tag/v0.23.2>, whose `tree-sitter-html.tar.xz` holds no `queries/tags.scm` | `c48fcd82c7ea8bf943180088ba7f28c48b2bb5287874179168bf9d31e394cf85` |
| `javascript/tree-sitter-javascript.wasm` | <https://github.com/tree-sitter/tree-sitter-javascript/releases/tag/v0.25.0> | `5fb488d0cabb4775a594bab85682de5ad6ce83c0d6ac997a9f82dd084d571240` |
| `javascript/tags.scm` | same release, `tree-sitter-javascript.tar.gz` (SHA-256 `3385229430f686c6ff6e756168d7e05a01da4c45acb7708239edc9fa9ee41514`) | `6ef988cce5a428a15b5460e3ee96f1478705f965fc6e848a91a18bfa6c6f0212` |
| `go/tree-sitter-go.wasm` | <https://github.com/tree-sitter/tree-sitter-go/releases/tag/v0.25.0> | `9504573f352b20be7f2f1911754d710622aedc15afff16d5ed8fb5645681aee7` |
| `go/tags.scm` | same release, `tree-sitter-go.tar.gz` (SHA-256 `ac412018d59f7cd5bb72fbde557e9ebf9fdfac12c5853f2bb03669f980a953bb`) | `d1a9b1f678fe0278b85054e2dc56a28ef26aa478b8c88fb2b0dd83cdcdb9db35` |
| `typescript/tree-sitter-typescript.wasm` | <https://github.com/tree-sitter/tree-sitter-typescript/releases/tag/v0.23.2> | `778025db5a8be0e70f8ccc3671e486dfeddd048c25d9e8a70c26de2e1bf6f97d` |
| `typescript/tags.scm` | `queries/tags.scm` at that tag (SHA-256 `b391288bcc71b513a5df7c9bb232d8bc7418d7e274b125aa0aa4bdd6121a0338`), a line feed, and `javascript/tags.scm`, which is the same at the tag v0.23.1 that TypeScript's grammar uses | `f4bf7fbd23cf628b69014aec145a80718506ad68c33ae5552c42a7bae7053450` |
| `shell/tree-sitter-bash.wasm` | <https://github.com/tree-sitter/tree-sitter-bash/releases/tag/v0.25.1>, whose `tree-sitter-bash.tar.gz` holds no `queries/tags.scm` | `8292919c88a0f7d3fb31d0cd0253ca5a9531bc1ede82b0537f2c63dd8abe6a7a` |
| `apex/tree-sitter-apex.wasm` | `docs/playground/tree-sitter-apex.wasm` of <https://github.com/aheber/tree-sitter-sfapex> at the commit `9c07659fb5697b5db8d57a9bd4478e5577baf42c`, the same file as in the npm package `web-tree-sitter-sfapex` 3.0.2 | `e76aa57c9a9b5c29dad55a251372c1437876373f9da2f898ae41bd09b246d897` |
| `yaml/tree-sitter-yaml.wasm` | <https://github.com/tree-sitter-grammars/tree-sitter-yaml/releases/tag/v0.7.2>, whose `tree-sitter-yaml.tar.gz` holds no `queries/tags.scm` | `0a0e5ebcfeb0b2bf272d071396eeed107b2c4b2617b69d5959b13f78b357a4d6` |
| `lean/tree-sitter-lean-lazy.wasm` | <https://github.com/travitch/tree-sitter-lean-lazy/tree/f5ff94e3b3c7dbbd0d8efbf788dadb9add57e867>, built by [`scripts/build-lean-grammar.sh`](../../../../../scripts/build-lean-grammar.sh) | `80e632205ba71292fd46a1f84fb4061cc9f4ed233d2fd73d3d832829bc8e2e74` |
| `postgres/tree-sitter-postgres.wasm` | <https://github.com/gmr/tree-sitter-postgres/releases/tag/v19.0.0>, whose `tree-sitter-postgres.tar.gz` holds no `tags.scm` | `5147a8d6816424d3dc3527e824ff1579d392441a6de5b2ca54e35f2d0314413c` |

The release assets' SHA-256 digests match those GitHub publishes for them, except for the `.wasm` files of TypeScript, Apex and HTML, for which it publishes none. The tests compute each grammar's pin checksum ([grammar assets](../../../../../docs/code.mara.md#grammar-assets)) from these files.
