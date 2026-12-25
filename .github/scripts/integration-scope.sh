#!/usr/bin/env bash
# Compare the proposed merge to its base. Treat a rename as two changes so
# moving a helper or suite cannot hide its old consumers.
set -euo pipefail

scope=full
release=false
wasm=false
declare -A suites=()

select_scope() {
  if [[ $scope == validate ]]; then
    scope=$1
  elif [[ $scope != "$1" ]]; then
    # Mixed changes need the union of Nx projects and integration suites.
    scope=affected
  fi
}

select_suites() {
  select_scope suites
  for suite in "$@"; do suites[$suite]=1; done
}

if [[ $GITHUB_EVENT_NAME == pull_request ]]; then
  git diff --no-renames --name-only -z "$BASE" HEAD > "$RUNNER_TEMP/changes"
  scope=validate
  while IFS= read -r -d '' path; do
    case "$path" in
      # No test, build or package reads the agent rules either.
      docs/*|.zban/*|AGENTS.md) ;;
      packages/mara-npm/*|packages/mara-browser/*) select_scope packages ;;
      crates/*/Cargo.toml) scope=full; break ;;
      crates/mara-node/*) select_scope node ;;
      crates/mara-in-process/tests/*) select_scope in-process ;;
      crates/mara/tests/support/grammars.rs) select_suites code daemon hosts performance template ;;
      crates/mara/tests/support/requests.rs) select_suites daemon mcp ;;
      crates/mara/tests/support/daemons.rs) select_suites code daemon performance ;;
      crates/mara/tests/support/derived.rs) select_suites daemon performance ;;
      crates/mara/tests/support/grammar_server.rs) select_suites code performance ;;
      crates/mara/tests/support/reporters.rs) select_suites results template ;;
      crates/mara/tests/support/corpus.rs|crates/mara/tests/support/legacy_project.rs)
        select_suites hosts performance ;;
      crates/mara/tests/support/*|crates/mara/tests/fixtures/*) scope=affected; release=true ;;
      crates/mara/tests/*)
        test_path=${path#crates/mara/tests/}
        suite=${test_path%%/*}
        suite=${suite%.rs}
        if [[ $suite =~ ^[a-z_]+$ && ( -f crates/mara/tests/$suite/main.rs || -f crates/mara/tests/$suite.rs ) ]]; then
          select_suites "$suite"
        else
          scope=affected
          release=true
        fi ;;
      crates/mara/*) scope=affected; release=true; wasm=true ;;
      crates/mara-engine/tests/*|crates/docs-checks/*) scope=affected ;;
      crates/mara-engine/*) scope=affected; release=true; wasm=true ;;
      crates/mara-wasm/*) scope=affected; wasm=true ;;
      crates/*) scope=full; break ;;
      *) scope=full; break ;;
    esac
  done < "$RUNNER_TEMP/changes"
# No test, build or package reads the issues. The code of a push that changes nothing else has its
# full run on an earlier commit. A push without a known previous commit gets the full run.
elif [[ $GITHUB_EVENT_NAME == push ]] && git cat-file -e "$BASE^{commit}" 2> /dev/null; then
  if git diff --quiet "$BASE" HEAD -- . ':(exclude).zban'; then scope=validate; fi
fi

# Keep these flags independent of the functional shard choice. A mixed diff
# can include a performance helper as well as a browser or Node change.
if [[ $scope == full || -v suites[performance] ]]; then release=true; fi
if [[ $scope == full ]]; then wasm=true; fi

browser=true
case "$scope" in
  validate|in-process) browser=false ;;
  suites) if [[ ! -v suites[hosts] ]]; then browser=false; fi ;;
esac
echo "Functional checks: $scope ${!suites[*]}"
echo "Optimized tests: $release. WebAssembly checks: $wasm."
{
  echo "scope=$scope"
  echo "suites=${!suites[*]}"
  echo "browser=$browser"
  echo "release=$release"
  echo "wasm=$wasm"
} >> "$GITHUB_OUTPUT"
