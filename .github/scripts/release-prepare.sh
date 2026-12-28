#!/usr/bin/env bash
# Prepare of release.yml, run at the root of the checked-out commit:
#
#   release-prepare.sh
#
# Environment: DRY_RUN, `true` or `false`; REF, the dispatched ref; GITHUB_OUTPUT. Refuses what
# Prepare refuses, then writes `sha`, `version` and `packages`, the JSON list of
# {name, native, tarball} of `releasePackages` in packages/mara-npm/scripts/packages.mjs, native
# packages first.
set -euo pipefail

script=$(readlink -f "${BASH_SOURCE[0]}")
here=$(dirname "$script")

sha=$(git rev-parse HEAD)
version=$(cargo metadata --no-deps --format-version 1 --offline --locked |
  jq -r '.packages[] | select(.name == "mara") | .version')
echo "commit $sha, version $version, dry run $DRY_RUN"

semver='^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-(0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*)(\.(0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*))*)?$'
if ! [[ $version =~ $semver ]]; then
  echo "::error::the version \"$version\" is not SemVer without build metadata"
  exit 1
fi
if [ "$DRY_RUN" = false ] && [ "$REF" != refs/heads/main ]; then
  echo "::error::a publication runs only from refs/heads/main, not $REF"
  exit 1
fi

packages=$(node --input-type=module -e '
  const [table, version] = process.argv.slice(1);
  const { releasePackages } = await import(table);
  console.log(JSON.stringify(releasePackages(version)));
' "$here/../../packages/mara-npm/scripts/packages.mjs" "$version")
jq . <<<"$packages"

{
  echo "sha=$sha"
  echo "version=$version"
  echo "packages=$packages"
} >>"$GITHUB_OUTPUT"
