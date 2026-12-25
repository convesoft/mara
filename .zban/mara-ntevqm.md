---
title: Deleting or moving an item that ends in a multibyte character panics
status: todo
type: bug
priority: high
tags:
  - slop-audit
created_at: 2026-12-25T15:41:51Z
---

`mara item delete` and `mara item move` crash with a Rust panic when the last character of the item is not ASCII, such as `é`. The item cannot be deleted or moved until its text changes. Nothing is written, so no data is lost.

```sh
mara --no-daemon project init --template lean
mkdir docs
printf '<a id="01M7FX0A000000000000000001"></a>\n\n## Cafe\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-CAFE |\n| Status | Draft |\n\nServe café' > docs/a.mara.md
mara --no-daemon item delete REQ-CAFE
```

```text
thread 'main' panicked at crates/mara-engine/src/write.rs:800:34:
start byte index 135 is not a char boundary; it is inside 'é' (bytes 134..136 of string)
```

The exit status is 101. `mara --no-daemon item move REQ-CAFE docs/b.mara.md` gives the same panic, and so does a file that ends in a newline.

Cause: `remove` at `crates/mara-engine/src/write.rs:527` passes `span.end - 1` to `line_end`, which slices the text there. That byte can be the middle of a character.

See REQ-DELETE-ITEM and REQ-MOVE-ITEM in [authoring](../docs/authoring/index.mara.md).

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the lead of the audit and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`.

- [ ] `item delete` and `item move` work for an item whose last character takes two, three or four bytes, with and without a newline at the end of the file
- [ ] A CLI test covers both commands and compares the rest of the file
