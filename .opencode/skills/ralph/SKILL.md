---
name: ralph
description: Convert PRDs into Ralph prd.json files and run an OpenCode-compatible autonomous story loop. Use when asked to convert a PRD to Ralph format, create prd.json, run Ralph with OpenCode, or execute PRD stories one at a time until complete.
license: MIT
compatibility: opencode
metadata:
  source: https://github.com/snarktank/ralph
  adapted-for: opencode
---

# Ralph for OpenCode

Adapted from `snarktank/ralph` for OpenCode skills.

## What Ralph Does

Ralph turns a PRD into a small, ordered story list and executes one story per fresh agent run. State persists through:

- Git history
- `scripts/ralph/prd.json`
- `scripts/ralph/progress.txt`
- Reusable notes added to nearby `AGENTS.md` files

## When To Use

Use this skill when the user asks to:

- Convert a PRD into `prd.json`
- Prepare work for autonomous implementation
- Run Ralph with OpenCode
- Continue a Ralph run
- Mark PRD stories complete one at a time

## Repository Setup

Use this project-local layout:

```text
scripts/
└── ralph/
    ├── prd.json
    ├── progress.txt
    └── archive/
```

Create missing folders as needed.

## Convert PRD To prd.json

Read the source PRD, usually `tasks/prd-[feature].md`, and write `scripts/ralph/prd.json`:

```json
{
  "project": "Project Name",
  "branchName": "ralph/feature-name",
  "description": "Short feature description",
  "userStories": [
    {
      "id": "US-001",
      "title": "Small story title",
      "description": "As a user, I want a feature so that I get value.",
      "acceptanceCriteria": [
        "Specific verifiable criterion",
        "Typecheck passes"
      ],
      "priority": 1,
      "passes": false,
      "notes": ""
    }
  ]
}
```

Rules:

- Split large PRD sections into stories small enough for one OpenCode run.
- Order stories by dependency, then document order.
- Set `passes: false` for every new story.
- Use sequential IDs: `US-001`, `US-002`, etc.
- Always include `Typecheck passes`.
- Include `Tests pass` when the story touches testable logic.
- Include `Verify in browser using browser/devtools skill` for UI stories.

## Archive Previous Runs

Before overwriting `scripts/ralph/prd.json`, check if it has a different `branchName`.

If the branch differs and `progress.txt` has useful content:

1. Create `scripts/ralph/archive/YYYY-MM-DD-feature-name/`.
2. Copy old `prd.json` and `progress.txt` there.
3. Reset `progress.txt` with a fresh header.

## OpenCode Autonomous Loop

You can use Ralph directly inside OpenCode by loading this skill and asking it to continue the goal:

```text
Load the ralph skill.
Run Ralph Goal Mode for this repository.
Continue scripts/ralph/prd.json from the highest-priority story where passes=false.
Do exactly one story, verify it, update prd.json/progress.txt, and commit if checks pass.
If all stories are complete, reply <promise>COMPLETE</promise>.
```

Direct OpenCode usage should not require specifying a model. Use whatever model the current OpenCode session is already using.

## Optional PowerShell Runner

This skill also includes a Windows helper script that works like a durable goal runner outside the TUI:

```powershell
powershell -ExecutionPolicy Bypass -File .opencode/skills/ralph/scripts/Invoke-RalphOpenCode.ps1 -MaxIterations 10
```

Optional parameters:

```powershell
powershell -ExecutionPolicy Bypass -File .opencode/skills/ralph/scripts/Invoke-RalphOpenCode.ps1 -MaxIterations 10 -Model "provider/model" -Agent "build"
```

The runner does not set a model by default. If you pass `-Model`, use the full OpenCode model id from `opencode models`, such as `xai/grok-build-0.1` or `openrouter/x-ai/grok-build-0.1`.

If this skill is installed globally, pass the target repository:

```powershell
powershell -ExecutionPolicy Bypass -File "$env:USERPROFILE/.config/opencode/skills/ralph/scripts/Invoke-RalphOpenCode.ps1" -ProjectPath "D:/path/to/repo" -MaxIterations 10
```

The script calls `opencode run` repeatedly. Each run gets a fresh prompt and should complete exactly one unfinished story.

Goal state is written to:

```text
scripts/ralph/goal_state.json
```

Possible statuses:

- `running`
- `complete`
- `blocked`
- `iteration_limit`

## Per-Iteration Agent Instructions

When running a Ralph iteration manually or through the script, follow this contract:

1. Read `scripts/ralph/prd.json`.
2. Read `scripts/ralph/progress.txt`, especially `## Codebase Patterns`.
3. If `codebase-memory-mcp` tools are available, prefer `search_graph`, `trace_path`, and `get_code_snippet` for code discovery before falling back to text search.
4. Ensure the current git branch matches `branchName`; create it from the current base if missing.
5. Pick the highest-priority story where `passes` is `false`.
6. Implement only that story.
7. Run the project's relevant checks.
8. After checks pass, update the codebase knowledge graph with `codebase-memory-mcp`:
   - Call `index_repository(repo_path=<current repo path>, mode="moderate", persistence=true)`.
   - Then call `index_status(project=<indexed project name>)` when possible.
   - Keep `.codebase-memory/graph.db.zst` if it is produced; include it in the story commit.
   - If MCP indexing is unavailable, record the skip reason in `progress.txt` but do not mark the story blocked solely because indexing was unavailable.
9. Add reusable discoveries to nearby `AGENTS.md` files only when they help future work.
10. Commit all story changes with `feat: [Story ID] - [Story Title]` only after checks and knowledge-graph update pass or are explicitly recorded as skipped.
11. Update that story to `passes: true`.
12. Append a progress entry to `scripts/ralph/progress.txt`.
13. Keep `scripts/ralph/goal_state.json` current when it exists. Use status `running`, `complete`, `blocked`, or `iteration_limit`.

Progress entry format:

```markdown
## [Date/Time] - [Story ID]
- What was implemented
- Files changed
- Checks run
- Codebase memory update:
  - [index_repository/index_status result, or skip reason]
- Learnings for future iterations:
  - [Reusable pattern or gotcha]
---
```

## Stop Condition

After a story completes, check whether all stories have `passes: true`.

If all stories are complete, reply exactly:

```text
<promise>COMPLETE</promise>
```

Otherwise, end normally. The next loop iteration will pick up the next unfinished story.

## Safety Rules

- Work on one story per iteration.
- Do not mark a story as passing unless checks pass or the user explicitly accepts the remaining risk.
- Do not commit broken code.
- Keep changes focused.
- If checks fail, leave `passes: false`, record the failure in `progress.txt`, and do not commit.
- Preserve unrelated user changes.

## MIT License Notice

This skill adapts instructions from `snarktank/ralph`.

MIT License. Copyright (c) 2026 snarktank.

Permission is granted to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the software, subject to inclusion of the copyright and permission notice in substantial copies.
