---
title: Make the npm package's tests fail when the behavior they name breaks
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:18:14Z
closed_at: 2026-12-25T20:12:02Z
---

## Goal

The tests of the npm package that pass today even when the behavior they name is broken fail when it breaks.

## Context

An audit of the repository found 18 tests or groups of tests in 13 files under `packages/mara-npm/tests` whose assertions miss the regression that their title names. The code under test is mostly `.github/scripts/*.sh`, `scripts/*.sh`, `scripts/test-evidence.mjs`, `packages/mara-npm/scripts` and `packages/mara-npm/bin`.

This issue changes test files only. It implements no Mara item. The tests keep their `@mara verifies` markers for ADR-COPY-DEPENDENCY-BUILDS, ADR-SOUFFLE-USER-CACHE, ADR-TEST-EVIDENCE, REQ-RUN-WITHOUT-TOOLCHAIN and REQ-CLI-MCP-PARITY.

## Tasks

- [x] Strengthen the tests named by the 18 findings, or record why one is skipped
- [x] For each, run the old and the new test on a deliberately broken script: the old one passes and the new one fails
- [x] Run each strengthened test ten times in a row on the unchanged scripts
- [x] Compare the verification links and tests with the base, and run the local checks

## Summary of Changes

All 18 findings are applied. No test was added or removed.

- `npm-03/f4`: compare the copied files and what the script says. A worktree with its own build keeps its file and the script says nothing.
- `npm-03/f9`: the packages after the one left out still have their dry run, and a registry error is reported for the package that met it.
- `npm-03/f10`: the winning run and artifact are neither first nor last in GitHub's list.
- `npm-04/f1`: every host must return the `requirement-has-basis` violation as a result, not as an error, and the CLI must exit 1. The dispatcher's messages must name the version, how to reinstall and the supported platforms.
- `npm-05/f1`: each file that the manifest exports, types included, is in the tarball.
- `npm-05/f2`: the packages of a release are written out in the test.
- `npm-05/f4`: each native package is read three times between its publication and that of the dispatcher, where the first two reads do not show it.
- `npm-05/f5`: two unchanged dist-tags come back in the opposite order.
- `npm-05/f6`: the packed test program checks its arguments and records its runs. The first one fails, as without a native package, so that the retry has something it could wrongly reuse.
- `npm-05/f7`: check the exit status of `dist-tags` for an unknown package.
- `npm-06/f1`, `f2`: the stand-ins require of a build what the real build scripts do, and the smoke run must be what fails.
- `npm-06/f9`, `f10`, `f11`: the log keeps the boundaries of Nx's arguments, the remote tag is still there after a recovery, a re-run finds the release, and the release ID comes from the stub.
- `npm-07/f2`, `f4`: require the three queries by kind and name, compare all three saved result files, and leave out the crate's report as well as the npm one.
- `npm-07/f7`: comment lines no longer count. The steps are found by whole lines and must be unconditional. The runner of each matrix job and the inputs of the shared download step are checked.

`npm-05/f6` needed a small fixture change: `pack` in `support.ts` takes the source of the packed program instead of the text it prints.

## Proof

- 36 breakages of the scripts, the workflow or the test's own input, each with the old and the new test. In 34 the old test passed and the new one failed. The other two are correct behavior that the old tests of `npm-06/f10` refused, a quiet `git tag -d` and other release IDs, and the new tests accept them.
- `npm-04/f1` was proven on packages built from changed source and installed by `mara-npm:verify-install`, in four builds: the dispatcher's messages, clients that reject the result, an exit status 0 with `isError` over MCP, and another rule in the JSON form.
- `npm-06/f2` guards against an error of the test's own `sha256sum`, so that error was injected into copies of the old and the new test.
- Ten runs in a row of the 12 other files and of `verify-install` passed, except its three GLIBC cases. Those fail on this machine before and after the change, because its glibc is newer than that of the release image.
- `pnpm run checks:fast` passes: 248 npm tests before and after. `verification-changes` and `test-changes` report only `complete`, with 1,266 tests on both sides. No marker was lost or moved.

Ruled out: a YAML parser for the workflow tests, because the package has none and this change adds no dependency.

## Changes after the first review

- `npm-07/f7`: the inputs of a step count only under its `with`. Moving the token of the shared download step to `env` passed the first version and now fails.
- `npm-05/f6`: the packed program itself records whether an earlier run had the same directory or cache. The count of downloads that it replaces depended on npm's retries.
- `npm-04/f1`: the two platform labels are written out. A dispatcher that gives arm64 the label of x64 passed the first version and now fails.

The breakages of these tests were repeated on the new version, and so were the ten runs and the local checks.

## Changes after the second review

- `npm-07/f7`: a command counts only as the whole `run` of its step. The version before accepted it inside a condition of a longer script, which the test on `main` refused. The native build packs in a longer script, so that command must be at the script's outer level.

## Changes after the third review

- `npm-07/f7`: a line counts only as a key of its step, and an input only as a key of its `with`. The version before accepted a command that was an input of another action, which the test on `main` refused.
- `npm-07/f7`: the step of the native build that checks GCC and packs is compared as a whole. The version before accepted the check inside a condition that skips it on arm64.

All breakages of `workflow.test.ts` were repeated on the new version, with the two of the review, and so were its ten runs and the local checks.

## Changes after the fourth review

- `npm-07/f7`: the checks of the release steps read the workflow as YAML, with `readYamlFile` of Nx, from which this test already imports. This replaces the regular expressions, which each review found a new way past: this time a folded continuation line and a quoted `if`. It also corrects what is ruled out above: no new dependency is needed for a parser.
- The matrix of a job may hold only `os`, so that an `exclude` cannot leave out a platform.
- The other tests of the file read the raw text again, as on `main`. Without its comment lines, a comment inside a folded command went unseen.

All breakages of `workflow.test.ts` were repeated on the new version, with the three of the review and an `exclude`, and so were its ten runs and the local checks.

## Changes after the fifth review

- `npm-07/f7`: a checked step must equal the expected one in everything but its `id` and `name`, so that no other key, such as `shell: bash -n {0}`, disables it. No earlier step may run its target.
- `npm-07/f7`: both steps of the tarball action are compared, so that the collection reads the directory that the download fills.

All breakages of `workflow.test.ts` were repeated on the new version, with the three of the review, and so were its ten runs and the local checks.

## Changes after the sixth review

- `npm-07/f7`: the checked jobs may hold only the keys they have today, with the shell of the workflow and no other variables, so that no inherited shell disables a step.
- `npm-07/f7`: no earlier step may record the tarballs, and Verify install uploads once. Only an action of a marketplace is compared without its version.
- The native build's step may be renamed, as before.

All breakages of `workflow.test.ts` were repeated on the new version, with those of the review, and so were its ten runs and the local checks.

## Changes after the seventh review

- `npm-07/f7`: an earlier step may not name a checked target or script command anywhere, so that a variable cannot hide it. An action of a marketplace must have a version, and any major version passes.

All breakages of `workflow.test.ts` were repeated on the new version, with the two of the review, and so were its ten runs and the local checks.

## Changes after the eighth review

- `npm-07/f7`: the version of an action must be a number. The version before took its own placeholder `@v*` for one when the workflow held it.

All breakages of `workflow.test.ts` were repeated on the new version, with the one of the review, and so were its ten runs and the local checks.

## Changes after the ninth review

- `npm-07/f7`: all steps of Verify install are compared as one list, in place of separate checks of their order and of the upload. A malformed extra download before the checked ones passed the version before, which the test on `main` refused.

All breakages of `workflow.test.ts` were repeated on the new version, with the one of the review, and so were its ten runs and the local checks.

## Changes after the tenth review

- `npm-07/f7`: all steps of Pack dispatcher, Build, Verify install and Registry check are compared as lists. Picking out some steps let an extra one run unseen before them, here a packing command taken from the matrix.
- The upload action must have the version that the test on `main` required.

All breakages of `workflow.test.ts` were repeated on the new version, with the one of the review and an older upload action, and so were its ten runs and the local checks.

## Changes after the eleventh review

This round replaces the comparison of whole step lists from the ninth and tenth reviews, and adds one test, so "no test was added" above no longer holds.

- `npm-07/f7`: each checked step of the release workflow and of the tarball action is found by the command, action or artifact it uses. It is compared by everything it does, without its `name`, its `id` and the messages that its script prints. Other steps may stand around it, unless one of them names the same command, action or artifact before it. The order is checked only where the test on `main` checked it.
- `npm-07/f7`: the whole test file reads the parsed workflow, so that a quoted `if: "false"` on a job counts, and the order of keys and the names of steps do not.
- `npm-07/f7`: the new test "every output of a step that the workflow and the tarball action read is one of a step before" fails when a step's `id` changes and a reference to it does not.
- `npm-03/f9`, `npm-05/f4`, `npm-06/f11`: three assertions of `main` are back beside the new ones. The skipped package has no success line of any version, no native package is read after the dispatcher's publication, and a recovery leaves the release without assets.

Proof:

- 172 deliberate breaks of the workflow and the action fail: other runners, steps and jobs disabled with a plain or quoted `false`, commented commands, wrong or missing download inputs, renamed ids, swapped steps and another shell. 13 harmless edits pass, among them new names for all steps, `echo` steps before every step, and the keys of every map reversed.
- The three breaks of the review for the assertions of `main` pass the version before and fail this one.
- Ten runs in a row of the four changed files passed, and so does `pnpm run checks:fast`. No marker was lost or moved.

Ruled out: comparing the whole list of steps, because it refuses harmless edits. The checks for other steps, job variables and job keys that `main` did not have are gone with it.

## Changes after the twelfth review

- `npm-07/f7`: a checked command in a variable of the job or the workflow counts as found before the steps, because an early step can run it. The test on `main` refused such a variable of the job.
- `npm-07/f7`: only expressions count as references to an output, not the same words in a step's name or message.
- `npm-05/f2`: the assertion of `main` on the order of the recorded packages is back beside the list written out in the test.

The breaks and harmless edits of `workflow.test.ts` were repeated with those of the review: 175 fail and 15 pass, as they must. Two natives in another order and a missing arm64 package both fail the test of Prepare. Ten runs in a row of both files and `pnpm run checks:fast` pass.

## Changes after the thirteenth review

- `npm-07/f7`: a step is passed over only when its whole script prints to the log. An `echo` that writes a checked command to `$GITHUB_ENV` or pipes it to a shell now counts. Messages of `echo` and `printf` may hold any words and quoted strings that run no other command.
- `npm-03/f10`: the cases of `main` are back beside the new ones: the newest run first in the list, and exactly two artifacts of one name.
- The same comparison of every other changed fixture with `main` brought back four more cases: a worktree's own build without files (`npm-03/f4`), dist-tags with one tag beside `next` (`npm-05/f5`), an `npx` whose first run of the program succeeds (`npm-05/f6`), and a missing report after a run that already missed it (`npm-07/f4`).

Of the edits of the workflow, 180 fail and 22 pass, as they must. The breaks of the review in `release-find-dry-run.sh`, and one of `copy-dependency-builds.sh` that replaces a build without files, fail on `main` and here, and passed the version before. Ten runs in a row of the five changed files and `pnpm run checks:fast` pass.

## Changes after the fourteenth review

- `npm-05/f5`: the test of a changed dist-tag covers a package with one tag beside `next`, as on `main`, and one with two.
- `npm-07/f7`: `printf -v`, and an expansion that assigns, set a variable and are no messages.
- `npm-07/f7`: a checked action or artifact is looked for only in steps with an action, so that no script is taken for it. Printing scripts may join their commands with `;`, `&&` or `||` and end in a comment.

Of the edits of the workflow, 189 fail and 33 pass, as they must. A check of the dist-tags that ignores a change when one tag is left fails on `main` and here, and passed the version before. Ten runs in a row of both files and `pnpm run checks:fast` pass.

## Changes after the fifteenth review

- `npm-07/f7`: inside a checked script only `echo` lines count as messages, because `printf` can set a variable that the next command reads. A step that does nothing but print may use any `echo` or `printf` that runs no other command, because its variables end with it.
- `npm-07/f7`: the test that the workflow sets none of the scripts' variables for tests ignores the names of steps and steps that only print. The test on `main` refused them.

Of the edits of the workflow, 198 fail and 40 pass, as they must. Ten runs in a row of the file and `pnpm run checks:fast` pass.

## Changes after the sixteenth review

- `npm-07/f7`: the test of the scripts' variables passes over the script of a step that only prints, and still reads its `env`, as on `main`.
- `npm-07/f7`: a printing step may redirect before its words, continue a line and stand in braces.

The test does not parse Bash. It knows `echo` and `printf` with words, quoted strings, separators, braces and a redirect to standard error. A step that prints in another way and names a checked command before it is refused, which is the safe side: the author sees it and can reword the message.

Of the edits of the workflow, 213 fail and 47 pass, as they must. Ten runs in a row of the file and `pnpm run checks:fast` pass.

## Changes after the seventeenth review

- `npm-07/f7`: a small scanner decides whether a step only prints, in place of a regular expression, which could take a command after an escaped space or in a continued line for a message. It refuses everything it does not know. The forms it knows can be combined.
- `npm-07/f7`: in a checked script only a plain `echo` line counts as a message.

The scanner was compared with Bash: of random scripts made of printing fragments and a stand-in for `pnpm`, it accepted 40,792, and none of them ran the stand-in or wrote a file. The same run finds 173 such scripts that the version before accepted.

Of the edits of the workflow, 221 fail and 52 pass, as they must. Ten runs in a row of the file and `pnpm run checks:fast` pass.

## Changes after the eighteenth review

- `npm-07/f7`: the scanner refuses a parenthesis in an expansion, such as a process substitution in a default value. It refuses each expression of GitHub that is not a plain name, also in quotes and comments, because its value becomes part of the script. A step with another shell than `bash` never counts as printing.
- `npm-07/f7`: only the script of a printing step is passed over, so that a checked command in its `env` counts.
- `npm-07/f7`: a quoted message may continue with a `#` on the next line.

The comparison with Bash now also runs each script without the variable that its expansions name. It accepted more than 20,000 random scripts, and none ran the stand-in or wrote a file. The same run finds 4,005 that the version before accepted.

Of the edits of the workflow, 231 fail and 54 pass, as they must. Ten runs in a row of the file and `pnpm run checks:fast` pass.

## Changes after the nineteenth review

- `npm-07/f7`: an expansion must start with the name of a variable, so that the command substitutions `${ command; }` and `${|command; }` of Bash 5.3 are refused.

The comparison with Bash 5.3.20 now holds these forms: none of 8,958 accepted scripts ran the stand-in or wrote a file, and 1,434 of those that the version before accepted did.

Of the edits of the workflow, 235 fail and 55 pass, as they must. Ten runs in a row of the file and `pnpm run checks:fast` pass.

## Changes after the twentieth review and the merge of main

- `npm-07/f7`: the scanner reads the format of `printf`. With `-v` or `%n`, Bash runs a command in the subscript of the name that `printf` sets. A format must now be one literal word or string without either, and starts with a `-` only after `--`.
- `main` is merged, because pull request 424 changed the release workflow and its test. The grammar catalog is checked in its own job. `runs()` keeps the refusal of 424 of an empty condition and of values that the test does not set, and reads the parsed condition, so that no form of it is unreadable.
- The merge of 424 alone leaves a gap: a quoted key `"if": false` on Prepare, Verify install or Dry run passes the test on `main`. It fails here, on each of the nine jobs.

The whole table was repeated on the merged workflow, with new cases for 424: 274 edits fail and 61 pass, as they must. Of random `printf` commands the scanner accepted 2,426, and none ran the stand-in. The same run finds 4 that the version before accepted. Ten runs in a row of the file and `pnpm run checks:fast` pass.

## Changes after the twenty-first review

- `npm-07/f7`: the scanner refuses a redirect right after a number or a name in braces. Bash reads `3>&2` and `{fd}>&2` as a redirect of that descriptor, so the `3` was no format and hid a `-v` after it.

Random scripts found only what their fragments could form. So every string of up to three of 39 characters and `>&2` was put at ten risky places of a printing command, such as before `-v`, before `%n` and before a command name. Of these 656,410 scripts the scanner accepts 145,153, and Bash 5.3.20 ran the stand-in for none. The same check finds the defect in the version before.

Of the edits of the workflow, 282 fail and 65 pass, as they must. Ten runs in a row of the file and `pnpm run checks:fast` pass.

## Changes after the twenty-second review

- `npm-07/f7`: a checked script is compared without the spaces, tabs and line feeds around it, and with every other character. `trim` of JavaScript also dropped a hard space, a byte order mark and other blanks, which Bash takes for a part of a word, so that the command fails.

The new cases put each of the 22 other characters that `trim` drops before and after the command of Dry run. The version before accepts them. The other `trim` in the file reads a condition, as on `main`.

Of the edits of the workflow, 357 fail and 66 pass, as they must. The comparison with Bash on 656,410 scripts was repeated and found nothing. Ten runs in a row of the file and `pnpm run checks:fast` pass.

## Changes after the twenty-third review

- `npm-07/f7`: a value of `with` or `env`, a condition and a name in `needs` must be a single value. `String` turned a list of one into its element, which GitHub refuses.
- `npm-07/f7`: a string inside an expression, such as `${{ 'Read steps.tarballs.outputs.directory' }}` in a step name, is no reference to an output.

To find such losses together, each value, key, step and job of `release.yml` and of the tarball action was changed in generic ways: as a list or map, longer, empty, in the other case, with a hard space, removed, and with an added key such as `if: false`. The test of `main` refuses 10 of the 2,501 edits that this one accepts. In three, a single job in `needs` is written as a list, which means the same. The other seven are a hard space after a condition and a longer runner name. There `main` reacts to the quotes around the new value: it accepts each of the seven without them.

Of the chosen edits of the workflow, 396 fail and 70 pass, as they must. The comparison with Bash on 656,410 scripts was repeated and found nothing. Ten runs in a row of the file and `pnpm run checks:fast` pass.

## Changes after the twenty-fourth review

- `npm-07/f7`: each step id of the workflow and of the tarball action must be one that GitHub accepts, and no job may use one twice, also in another case. A rename of an id with its references was free, so an invalid or repeated id passed, although GitHub refuses the workflow.

An id is the only name that this test lets change together with its references. The names of jobs, artifacts, inputs and variables stay written out.

Of the chosen edits of the workflow, 409 fail and 73 pass, as they must. Ten runs in a row of the file and `pnpm run checks:fast` pass.

## Changes after the twenty-fifth review

- `npm-07/f7`: the search for a dry run must read the SHA of the step that runs `release-prepare.sh`, whatever the id of that step. The test had the id `prepare` written out, so a rename with all its references failed.

Each id of the workflow and of the tarball action was renamed in turn with its references, and passes. No id is written out in the test now.

Of the chosen edits of the workflow, 414 fail and 83 pass, as they must. Ten runs in a row of the file and `pnpm run checks:fast` pass.

## Changes after the twenty-sixth review

- `npm-07/f7`: the SHA must come from the step whose whole script is `release-prepare.sh`. A step that only names the script, such as `bash -n`, was taken for it.
- `npm-07/f7`: a step that a reference names must have the output: its local action declares it, or its script, also one in `.github/scripts`, writes it. So a reference is stale too when its old id went to another step. This holds for each id, not only for `prepare`.

The test knows no output of an action from a marketplace. A reference to one needs a line in `hasOutput`.

Of the chosen edits of the workflow, 453 fail and 94 pass, as they must. Ten runs in a row of the file and `pnpm run checks:fast` pass.

## Changes after the twenty-seventh review

- `npm-07/f7`: the step that runs `release-prepare.sh` is compared whole, so that no `if`, `continue-on-error` or other variable changes it.
- `npm-07/f7`: the test lists the four commands that write outputs, each with its outputs, and compares the whole command. The search in the text of a script, from the round before, took `cache_directory=` for `directory`. A step whose condition is a constant false has no output.

A new command or marketplace action whose output the workflow reads needs a line in that list. The test does not hold the steps that neither `main` nor the table checks, such as those that publish and attach: one of them can still be disabled without a failure here, as on `main`.

Of the chosen edits of the workflow, 489 fail and 93 pass, as they must. Ten runs in a row of the file and `pnpm run checks:fast` pass.
