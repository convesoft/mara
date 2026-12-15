---
title: Disable Nx author email lookups before any release rehearsal
status: done
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-t71trn
created_at: 2026-12-15T12:54:33Z
closed_at: 2026-12-15T13:15:13Z
---

Nx 24.0.6 uses commit email addresses to look up usernames through ungh.cc and GitHub, even for dry runs. The offline renderer test kept the author name with zero lookups when only username resolution was off. Disabling author credits removed the name.

- [x] Before any rehearsal, set `release.changelog.workspaceChangelog.renderOptions.applyUsernameToAuthors` to `false` in `nx.json`. Keep author credits enabled. Record the choice in ADR-DISPATCHED-RELEASE.
- [x] Test the effective workspace options offline with a synthetic author and a GitHub client that records lookup attempts. Assert zero calls, the author's name in the notes and no email address. Show that the test detects the default lookup without sending a request.
- [x] Cover the configuration used by Dry run, Tag and recovery in the release checks. Run the tests without publishing or pushing tags.

## Decisions made

- Keep author names in release notes. Disable username lookup in the workspace changelog shared by Dry run, Tag and recovery (ADR-DISPATCHED-RELEASE).

## Summary of changes

The pinned Nx renderer passed the synthetic email to the recording client once with the default settings. With the workspace settings it made zero calls and printed the name without the email. All 112 tests in `mara-npm:test` passed, including the release command checks. Mara validation reported no errors or warnings.
