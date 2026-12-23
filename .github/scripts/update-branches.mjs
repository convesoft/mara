import { fileURLToPath } from "node:url";

// The configured account opts in with squash auto-merge. The App never enables it or merges a PR.
function eligible(pr, repository, actorId) {
  return (
    pr.state === "open" &&
    !pr.draft &&
    pr.base.ref === "main" &&
    pr.head.repo?.full_name === repository &&
    pr.auto_merge?.merge_method === "squash" &&
    pr.auto_merge.enabled_by?.id === actorId
  );
}

export async function updateNext(request, repository, actorId, dryRun) {
  if (!Number.isSafeInteger(actorId) || actorId <= 0) throw new Error("Invalid MARA_UPDATER_ACTOR_ID");

  // Keep the oldest eligible PR at the front until it lands or auto-merge is disabled.
  for (let page = 1; ; page++) {
    const pulls = await request(
      `pulls?state=open&base=main&sort=created&direction=asc&per_page=100&page=${page}`,
    );
    const next = pulls.find((pr) => eligible(pr, repository, actorId));
    if (!next) {
      if (pulls.length < 100) return "No eligible pull requests.";
      continue;
    }

    const { number, head } = next;
    const diff = await request(`compare/main...${head.sha}?per_page=1`);
    if (diff.behind_by === 0) return `#${number} already includes main.`;
    if (!(diff.behind_by > 0)) throw new Error(`Cannot determine how far #${number} is behind.`);

    // GitHub may still be calculating mergeability after a push to main.
    for (let attempt = 0; ; attempt++) {
      const live = await request(`pulls/${number}`);
      if (!eligible(live, repository, actorId) || live.head.sha !== head.sha) {
        throw new Error(`#${number} changed while checking it. Recheck the pull request.`);
      }
      if (live.mergeable === true) break;
      if (live.mergeable === false) throw new Error(`Resolve conflicts in #${number}.`);
      if (attempt === 3) throw new Error(`Mergeability unknown for #${number}. Retry this run.`);
      await new Promise((resolve) => setTimeout(resolve, 1000 * (attempt + 1)));
    }
    if (dryRun) return `Would update #${number} at ${head.sha}.`;
    await request(`pulls/${number}/update-branch`, { expected_head_sha: head.sha });
    return `Requested an update of #${number} at ${head.sha}.`;
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const { GITHUB_REPOSITORY, GITHUB_EVENT_NAME, GH_TOKEN, MARA_UPDATER_ACTOR_ID } = process.env;
  const dryRun = !["push", "pull_request_target"].includes(GITHUB_EVENT_NAME);
  async function request(path, body) {
    const response = await fetch(`https://api.github.com/repos/${GITHUB_REPOSITORY}/${path}`, {
      method: body ? "PUT" : "GET",
      headers: { Authorization: `Bearer ${GH_TOKEN}`, "Content-Type": "application/json" },
      body: JSON.stringify(body),
      signal: AbortSignal.timeout(30000),
      redirect: "error",
    });
    if (!response.ok) throw new Error(`GitHub returned ${response.status} for ${path}`);
    return response.json();
  }
  console.log(await updateNext(request, GITHUB_REPOSITORY, Number(MARA_UPDATER_ACTOR_ID), dryRun));
}
