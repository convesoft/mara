---
title: Decide whether consumers may list code as an external input
status: done
type: task
tags:
  - maintainer
parent: mara-qzp1gd
created_at: 2026-12-16T06:45:10Z
closed_at: 2026-12-16T06:53:11Z
---

Both release candidates accept custom consumers listing `code` in `inputs`. No shipped template lists it. See mara-zd8a9x for both ways the shared completeness fact can give a wrong answer.

- [x] The maintainer selected the compatibility policy for mara-zd8a9x, including how existing projects migrate and which operations remain available.

## Decisions made

The maintainer approved reserving `code` as a consumer input when planning an affected entry, with or without code links. Report `invalid-relation` at the input configuration line. Tell authors to rename the input, external relation and request key together, for example to `code_record`.

Rejecting the project at load time would block unrelated reads. Keeping the input name legal would require rules to distinguish two sources that share one fact in `mara.dl` v1.

## Summary of Changes

Recorded the approved policy for implementation in mara-zd8a9x. Unrelated reads, internal helper relations, other inputs and `mara.dl` v1 stay unchanged. Checked both reported cases against the rule planning boundary, including the case without a request completeness claim.

See REQ-EXTERNAL-RECORDS-AS-SUPPLIED, REQ-UNAVAILABLE-NOT-PARTIAL, REQ-CODE-MARKER-LINKS and REQ-PROJECT-AUTHORED-LOGIC.
