/**
 * 重新运行因分不到机器而被取消的任务。
 *
 * 用法：node scripts/rerun-lost-jobs.mjs <运行编号>，需要 GH_TOKEN 与 GH_REPO。
 *
 * GitHub 的 macOS 机器不足时，任务排队约 15 分钟后会被取消，整次运行随之显示为失败。
 * 这类任务从未开始执行，重新运行不会掩盖真正的错误。只要有任务确实失败，就不做任何处理。
 */
import { execFileSync } from "node:child_process";
import { pathToFileURL } from "node:url";

const MAX_RERUNS = 6;
/** 机器紧张通常会持续一段时间，立即重试的意义不大。 */
const PAUSE_MINUTES = 10;
const POLL_MINUTES = 1;

/** 没有分配到机器的任务：被取消、没有机器编号，也没有执行过任何步骤。 */
export function isLost(job) {
  return job.conclusion === "cancelled" && job.runner_id === 0 && job.steps.length === 0;
}

/** 只有在全部问题都是分不到机器时才值得重试。 */
export function shouldRerun(jobs) {
  const failed = jobs.some((job) => ["failure", "timed_out"].includes(job.conclusion));
  return !failed && jobs.some(isLost);
}

const gh = (...args) => execFileSync("gh", args, { encoding: "utf8" });
const api = (path) => JSON.parse(gh("api", path));
const sleep = (minutes) => new Promise((resolve) => setTimeout(resolve, minutes * 60_000));

/** 分支上已有新提交时不再重试：重新运行旧提交会取消新提交正在进行的检查。 */
function isOutdated(run) {
  if (run.event !== "push" || run.path.endsWith("release.yml")) return false;
  const [latest] = api(`repos/{owner}/{repo}/commits?sha=${run.head_branch}&per_page=1`);
  return latest.sha !== run.head_sha;
}

async function main(id) {
  const path = `repos/{owner}/{repo}/actions/runs/${id}`;
  for (let count = 1; count <= MAX_RERUNS; count += 1) {
    const { jobs } = api(`${path}/jobs?per_page=100`);
    if (!shouldRerun(jobs)) return console.log("Nothing was lost to missing machines.");
    console.log(
      `Lost: ${jobs
        .filter(isLost)
        .map((job) => job.name)
        .join(", ")}`,
    );
    await sleep(PAUSE_MINUTES);
    const run = api(path);
    if (run.status !== "completed") return console.log("Someone has already started it again.");
    if (isOutdated(run)) return console.log("A newer commit exists.");
    gh("run", "rerun", id, "--failed");
    console.log(`Rerun ${count} of ${MAX_RERUNS} started.`);
    do await sleep(POLL_MINUTES);
    while (api(path).status !== "completed");
    if (api(path).conclusion === "success") return console.log("The run has passed.");
  }
  console.log("No machine was available. Run it again later.");
}

const [, script, id] = process.argv;
if (script && import.meta.url === pathToFileURL(script).href) await main(id);
