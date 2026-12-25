#!/usr/bin/env bash
# Prepare of release.yml, in a live run only:
#
#   release-find-dry-run.sh
#
# Looks for the dry run whose packages this run publishes: the newest successful manual dispatch of
# release.yml on `main` with the commit $SHA whose Dry run job passed and whose Publish job was
# skipped, which no live run has, and which still has the artifact of Pack dispatcher and of each
# of its Verify install jobs. Writes its ID to GITHUB_OUTPUT as `dry_run_id` and the IDs of those
# artifacts, comma-separated, as `dry_run_artifacts`; both are empty without such a run, and the
# live run is then a full run. Prints which of the two it is. The checksums lie beside the tarballs
# in the artifacts, so only these checks of the run tell where the tarballs come from. A failed or
# unreadable answer of GitHub fails the script and never reads as absence. Environment: GH_TOKEN,
# with `actions: read`, GH_REPO, SHA, GITHUB_OUTPUT.
set -euo pipefail

# Prints the list <key> of the answer to repos/$GH_REPO/actions/<path>.
list() {
  local path=$1 key=$2
  # `-s` makes an empty answer fail with jq 1.6 too, whose `-e` passes one.
  gh api "repos/$GH_REPO/actions/$path" | jq -cse --arg key "$key" '.[0][$key] | arrays' || {
    echo "::error::GitHub gave no usable answer for actions/$path; rerun this job" >&2
    return 1
  }
}

# Standalone assignments, so that a failed lookup stops the script.
runs=$(list "workflows/release.yml/runs?head_sha=$SHA&per_page=100" workflow_runs)
candidates=$(jq -r --arg sha "$SHA" '
  map(select(.head_sha == $sha and .head_branch == "main" and .event == "workflow_dispatch"
    and .status == "completed" and .conclusion == "success"))
  | sort_by(-.id)[] | "\(.id) \(.html_url)"' <<<"$runs")
entries=()
[ -z "$candidates" ] || mapfile -t entries <<<"$candidates"

id=
artifacts=
for entry in "${entries[@]}"; do
  read -r run url <<<"$entry"
  jobs=$(list "runs/$run/jobs?per_page=100" jobs)
  dry=$(jq '
    map(select(.name == "Dry run").conclusion) == ["success"]
    and map(select(.name == "Publish").conclusion) == ["skipped"]' <<<"$jobs")
  if [ "$dry" != true ]; then
    echo "$url is not a dry run that passed"
    continue
  fi
  names=$(jq -c '
    ["npm-dispatcher"]
    + map(.name | capture("^Verify install \\((?<os>.+)\\)$") | "npm-\(.os)")' <<<"$jobs")
  uploaded=$(list "runs/$run/artifacts?per_page=100" artifacts)
  # The artifact with the highest ID of each name, as actions/download-artifact takes it. Empty
  # unless each is still there.
  found=$(jq -r --argjson names "$names" '
    . as $all
    | [$names[] as $name | $all | map(select(.name == $name)) | max_by(.id)
        | select(. != null and .expired == false).id]
    | if length == ($names | length) then map(tostring) | join(",") else "" end' <<<"$uploaded")
  if [ -z "$found" ]; then
    echo "the dry run $url no longer has all of its packages"
    continue
  fi
  id=$run
  artifacts=$found
  echo "::notice title=Dry run reused::This run publishes the packages that the dry run $url built and verified on $SHA."
  break
done
if [ -z "$id" ]; then
  echo "::notice title=Full run::No dry run on main has packages for $SHA to reuse. This run builds and verifies them and does its own dry run before it publishes."
fi
{
  echo "dry_run_id=$id"
  echo "dry_run_artifacts=$artifacts"
} >>"$GITHUB_OUTPUT"
