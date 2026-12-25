---
title: The engineering gate implementation-ready passes when a risk document cannot be read
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-t3q6na
created_at: 2026-12-25T15:41:51Z
---

In a project from the `engineering` template, a document that Mara cannot read can turn a failed gate into a pass. The gate prints the error of the document but exits 0, so a script that trusts the exit status goes on although a blocking risk exists. `project validate` does exit 1 on the same project.

```sh
mara --no-daemon project init --template engineering
mkdir docs
cat > docs/req.mara.md <<'E'
# Requirements

---

## Need

| Type | Need |
| --- | --- |
| ID | NEED-1 |
| Status | Accepted |

Body.

---

## Requirement

| Type | Requirement |
| --- | --- |
| ID | REQ-1 |
| Status | Accepted |
| Satisfies | NEED-1 |

Body.

---

## Verification

| Type | Verification |
| --- | --- |
| ID | VER-1 |
| Status | Accepted |
| Methods | test |
| Verifies | REQ-1 |

Body.
E
cat > docs/risks.mara.md <<'E'
# Risks

---

## Risk

| Type | Risk |
| --- | --- |
| ID | RISK-1 |
| Status | Accepted |
| Likelihood | likely |
| Consequence | severe |
| Threatens | REQ-1 |

Body.
E
mara --no-daemon project fix
mara --no-daemon query gate implementation-ready --id REQ-1    # failed: blocking_risk, exit 1
printf '\377\376' >> docs/risks.mara.md
mara --no-daemon query gate implementation-ready --id REQ-1    # passed, exit 0
```

The second run prints `gate implementation-ready: passed` and `docs/risks.mara.md:18: error[invalid-utf8]: the document is not UTF-8 text, so none of its items is read`. A document without read permission has the same effect.

Cause: no rule of `crates/mara/templates/engineering/rules/readiness.dl` reads `unread_document`, and the `unavailable` lists of the gates (`crates/mara/templates/engineering/config.toml:164-184`, `implementation-ready` at 168) do not cover it. `verified` and `release-ready` have the same gap in their lists but were not run.

REQ-TEMPLATE-GATES-PROVE-READINESS in [readiness](../docs/template/readiness.mara.md) says that a missing fact cannot prove readiness. An incomplete code scan already makes an item unavailable.

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the audit's second check and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`. The case without read permission was run only by the second check of the audit.

- [ ] The three engineering gates never pass while a document could not be read
- [ ] A test covers a document that is not UTF-8 and one that cannot be opened, for each gate
