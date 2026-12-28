---
title: Set the Blood port boundaries and account for every Rust-only check
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
created_at: 2026-12-28T16:17:08Z
---

Record the trial outcomes, how the executable, engine and hosts share work, and a replacement for every contract that a Rust-only test proves. Cover ADR-PORT-CHECKS, ADR-PORT-GRAMMARS, ADR-PORT-HOSTS, ADR-PORT-BASELINE, ADR-PORT-SANDBOX, ADR-PORT-LIBRARIES, ADR-PORT-PARITY, ADR-PORT-HOOKS, ADR-PORT-PROOF, ADR-PORT-EVIDENCE and ADR-PORT-TOOLS.

Compare to c63a0547 and the Blood 0.0.25 pin. Reproduce the risky paths on disposable projects, check the contract list against the enforcement map and test sources, run $interrogate on the design, resolve verified findings and split implementation work into dependent issues. Check the resulting graph with zban check. Run dev checks and compare verification and test changes with the base.

At a507931e the executable cases added in mara-sryn9a are on main. The 42 implementation and proof issues under mara-2h3wx1 start with mara-xxp8ea and mara-35a75w. The ledger in .audit/blood-contracts.tsv names 396 exact nextest identities. Its replacement checks are plans. Review each cited overlap before counting it. Supply results and the exact selected artifact with the evidence at acceptance.

Three independent design reviews reproduced nine findings, including the duplicate executable profile finding. Keep the four artifact identities, source and test cone binding, raw CLI inputs, JSON escape widths, protocol revisions, null parameters, portable wasm imports, resource ownership and replacement metadata in the design. The decisions and .audit/blood-port.tsv record the controls. The audit scope and Unicode deletion behavior remain with the maintainer.
