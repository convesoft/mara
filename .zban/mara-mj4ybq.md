---
title: The refusal of a grammar repository URL prints the credentials it rejects
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-h0hxa3
created_at: 2026-12-25T15:41:51Z
---

`mara code add` refuses a repository URL that holds credentials, and repeats the whole URL in the error. The password then ends up in terminal output and in CI logs.

```sh
mara --no-daemon project init --template lean
mara code add rust --repository 'https://user:secret@example.com/g' --version 1.0.0
```

```text
mara: error[invalid-argument]: `--repository`: `https://user:secret@example.com/g` is no grammar repository: it holds credentials, which a pin would publish; run `mara` for the usage
```

The exit status is 2.

Cause: `refuse` in `repository` at `crates/mara-engine/src/config.rs:157` puts the URL as written into every message. A URL with credentials that is refused for another reason, such as a query, goes through the same closure.

See [the commands that download](../docs/code.mara.md).

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the lead of the audit and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`.

- [ ] No refusal of a repository URL prints its user name or password, whichever check refuses it
- [ ] A test covers a URL with credentials that breaks another rule as well
