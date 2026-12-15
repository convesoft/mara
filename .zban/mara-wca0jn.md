---
title: Disable Nx author email lookups before any release rehearsal
status: in-progress
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-t71trn
created_at: 2026-12-15T12:54:33Z
---

Nx 24.0.6 uses commit email addresses to look up usernames through ungh.cc and GitHub, even for dry runs. The offline renderer test kept the author name with zero lookups when only username resolution was off. Disabling author credits removed the name.

- [ ] Before any rehearsal, set `release.changelog.workspaceChangelog.renderOptions.applyUsernameToAuthors` to `false` in `nx.json`. Keep author credits enabled. Record the choice in ADR-DISPATCHED-RELEASE.
- [ ] Test the effective workspace options offline with a synthetic author and a GitHub client that records lookup attempts. Assert zero calls, the author's name in the notes and no email address. Show that the test detects the default lookup without sending a request.
- [ ] Cover the configuration used by Dry run, Tag and recovery in the release checks. Run the tests without publishing or pushing tags.
