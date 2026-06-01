import fs from "node:fs/promises"
import path from "node:path"

const COOLDOWN_MS = 15_000

function hasUnfinishedStory(prd) {
  return Array.isArray(prd?.userStories) && prd.userStories.some((story) => story?.passes === false)
}

async function readJson(file) {
  try {
    return JSON.parse(await fs.readFile(file, "utf8"))
  } catch {
    return undefined
  }
}

async function writeJson(file, value) {
  await fs.writeFile(file, JSON.stringify(value, null, 2), "utf8")
}

function buildPrompt() {
  return `Load the ralph skill.

Run Ralph Goal Mode for this repository.

Continue scripts/ralph/prd.json from the highest-priority story where passes=false.

Required behavior:
1. Read scripts/ralph/prd.json and scripts/ralph/progress.txt.
2. If progress.txt proves a story is complete but prd.json still has passes=false, reconcile prd.json first.
3. Do exactly one unfinished story in this iteration.
4. Run the project-required verification commands.
5. If checks pass and codebase-memory-mcp tools are available, update the codebase knowledge graph with index_repository(repo_path=this repository, mode="moderate", persistence=true), then check index_status when possible.
6. Record the codebase memory update result or skip reason in progress.txt.
7. If checks pass, set that story passes=true, append progress.txt, update goal_state.json, and commit with feat: [Story ID] - [Story Title]. Include .codebase-memory/graph.db.zst in the commit when produced.
8. If all stories are complete, reply exactly <promise>COMPLETE</promise>.
9. If genuinely blocked, reply exactly <promise>BLOCKED</promise> and write the blocker to progress.txt.

Do not stop to ask what to do next while any story remains passes=false.`
}

export const RalphAutoContinue = async ({ client, directory }) => {
  return {
    event: async ({ event }) => {
      if (event.type !== "session.idle") return

      const sessionID = event.properties?.sessionID
      if (!sessionID) return

      const root = event.directory || directory
      if (!root) return

      const ralphDir = path.join(root, "scripts", "ralph")
      const prdFile = path.join(ralphDir, "prd.json")
      const goalFile = path.join(ralphDir, "goal_state.json")
      const hookStateFile = path.join(ralphDir, "hook_state.json")

      const prd = await readJson(prdFile)
      if (!hasUnfinishedStory(prd)) return

      const goal = (await readJson(goalFile)) || {}
      if (goal.status === "complete" || goal.status === "blocked") return

      const hookState = (await readJson(hookStateFile)) || {}
      const now = Date.now()
      if (hookState.sessionID === sessionID && now - Number(hookState.lastSentAt || 0) < COOLDOWN_MS) {
        return
      }

      await fs.mkdir(ralphDir, { recursive: true })
      await writeJson(hookStateFile, {
        sessionID,
        lastSentAt: now,
        lastSentAtIso: new Date(now).toISOString(),
        unfinishedCount: prd.userStories.filter((story) => story?.passes === false).length,
      })

      await writeJson(goalFile, {
        ...goal,
        objective: goal.objective || "Complete all user stories in scripts/ralph/prd.json",
        status: "running",
        mode: "opencode-hook",
        projectPath: root,
        sessionID,
        updatedAt: new Date(now).toISOString(),
      })

      await client.session.promptAsync({
        path: { id: sessionID },
        query: { directory: root },
        body: {
          parts: [
            {
              type: "text",
              text: buildPrompt(),
            },
          ],
        },
      })
    },
  }
}
