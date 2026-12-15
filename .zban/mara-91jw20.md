---
title: Clarify which item operations accept path and line references in the agent guide
status: in-progress
type: bug
discovered_from: mara-1tx322
created_at: 2026-12-15T17:36:04Z
---

The agent instructions say that an item can be named by ID, MID or `<path>:<line>`. Both `item move` and `item rename` take only an ID or MID. In a lean project at 8c96c96 and again at fb32fda, moving `docs/a.mara.md:1` fails with `unknown-item` even though an item starts at that line.

- [ ] Correct the instructions shown by `prime` and the bound and unbound MCP servers. State which operations need an ID or MID. Keep the existing request syntax.
- [ ] Check the description of JSON errors against actual versioned CLI and MCP responses.
- [ ] Verify the guide against a project created through the CLI and the existing MCP parity and guide suites. Check move and rename, and a single-file edit which does accept a path and line.

See REQ-AGENT-GUIDE, REQ-CLI-MCP-PARITY, REQ-MOVE-ITEM and REQ-RENAME-ID.
