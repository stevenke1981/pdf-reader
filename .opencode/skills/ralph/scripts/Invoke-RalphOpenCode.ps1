param(
    [int]$MaxIterations = 10,
    [string]$Model = "",
    [string]$Agent = "",
    [string]$ProjectPath = "",
    [switch]$DangerouslySkipPermissions
)

$ErrorActionPreference = "Stop"

function Get-ScriptRoot {
    if ($PSScriptRoot) {
        return $PSScriptRoot
    }

    return Split-Path -Parent $MyInvocation.MyCommand.Path
}

$scriptRoot = Get-ScriptRoot
$skillRoot = Split-Path -Parent $scriptRoot
if ([string]::IsNullOrWhiteSpace($ProjectPath)) {
    $repoRoot = Resolve-Path (Join-Path $skillRoot "..\..\..")
}
else {
    $repoRoot = Resolve-Path $ProjectPath
}
$ralphDir = Join-Path $repoRoot "scripts\ralph"
$prdFile = Join-Path $ralphDir "prd.json"
$progressFile = Join-Path $ralphDir "progress.txt"
$goalFile = Join-Path $ralphDir "goal_state.json"
$archiveDir = Join-Path $ralphDir "archive"
$lastBranchFile = Join-Path $ralphDir ".last-branch"

function Write-GoalState {
    param(
        [string]$Status,
        [int]$Iteration,
        [string]$Message
    )

    $state = [ordered]@{
        objective = "Complete all user stories in scripts/ralph/prd.json"
        status = $Status
        iteration = $Iteration
        maxIterations = $MaxIterations
        model = $Model
        agent = $Agent
        projectPath = $repoRoot.Path
        message = $Message
        updatedAt = (Get-Date -Format o)
    }

    $state | ConvertTo-Json -Depth 5 | Set-Content -Path $goalFile -Encoding utf8
}

if (-not (Get-Command opencode -ErrorAction SilentlyContinue)) {
    throw "opencode CLI was not found on PATH."
}

if (-not (Test-Path $prdFile)) {
    throw "Missing $prdFile. Use the ralph skill to convert a PRD before running the loop."
}

New-Item -ItemType Directory -Force -Path $ralphDir | Out-Null
New-Item -ItemType Directory -Force -Path $archiveDir | Out-Null

if (-not (Test-Path $progressFile)) {
    @(
        "# Ralph Progress Log"
        "Started: $(Get-Date -Format o)"
        "---"
    ) | Set-Content -Path $progressFile -Encoding utf8
}

$prd = Get-Content -Raw -Path $prdFile | ConvertFrom-Json
$currentBranch = [string]$prd.branchName

if ($currentBranch) {
    if (Test-Path $lastBranchFile) {
        $lastBranch = (Get-Content -Raw -Path $lastBranchFile).Trim()
        if ($lastBranch -and $lastBranch -ne $currentBranch) {
            $folderName = $lastBranch -replace "^ralph/", ""
            $archiveFolder = Join-Path $archiveDir ("{0}-{1}" -f (Get-Date -Format "yyyy-MM-dd"), $folderName)
            New-Item -ItemType Directory -Force -Path $archiveFolder | Out-Null
            Copy-Item -LiteralPath $prdFile -Destination (Join-Path $archiveFolder "prd.json") -Force
            if (Test-Path $progressFile) {
                Copy-Item -LiteralPath $progressFile -Destination (Join-Path $archiveFolder "progress.txt") -Force
            }
            @(
                "# Ralph Progress Log"
                "Started: $(Get-Date -Format o)"
                "---"
            ) | Set-Content -Path $progressFile -Encoding utf8
        }
    }

    Set-Content -Path $lastBranchFile -Value $currentBranch -Encoding utf8
}

Write-GoalState -Status "running" -Iteration 0 -Message "Goal-style Ralph loop started."

Write-Host "Starting Ralph for OpenCode goal. Max iterations: $MaxIterations"
Write-Host "Model: $Model"
Write-Host "Project: $($repoRoot.Path)"

for ($i = 1; $i -le $MaxIterations; $i++) {
    Write-GoalState -Status "running" -Iteration $i -Message "Running iteration $i of $MaxIterations."

    Write-Host ""
    Write-Host "==============================================================="
    Write-Host "  Ralph Goal Iteration $i of $MaxIterations"
    Write-Host "==============================================================="

    $prompt = @"
Load and follow the ralph skill.

You are running in Ralph Goal Mode.

Goal objective:
Complete all unfinished user stories in scripts/ralph/prd.json, one story per iteration, until all stories pass or you are genuinely blocked.

Use these files:
- scripts/ralph/prd.json
- scripts/ralph/progress.txt
- scripts/ralph/goal_state.json

Contract:
1. Read prd.json and progress.txt.
2. Pick the highest-priority user story where passes is false.
3. Implement exactly that one story.
4. Run the relevant quality checks for this project.
5. If checks pass, commit all story changes with message: feat: [Story ID] - [Story Title].
6. Set that story's passes field to true.
7. Append a progress entry to scripts/ralph/progress.txt.
8. If all stories are complete, reply exactly <promise>COMPLETE</promise>.
9. If you are blocked by missing credentials, unavailable services, or repeated check failures you cannot fix, reply exactly <promise>BLOCKED</promise> and explain the blocker in progress.txt.

If checks fail, do not commit, leave passes false, and record the failure in progress.txt.
"@

    $opencodeArgs = @("run", "--dir", $repoRoot.Path)
    if ($Model) {
        $opencodeArgs += @("--model", $Model)
    }
    if ($Agent) {
        $opencodeArgs += @("--agent", $Agent)
    }
    if ($DangerouslySkipPermissions) {
        $opencodeArgs += "--dangerously-skip-permissions"
    }
    $opencodeArgs += $prompt

    $output = & opencode @opencodeArgs 2>&1
    $output | ForEach-Object { Write-Host $_ }

    if (($output -join "`n") -match "<promise>COMPLETE</promise>") {
        Write-GoalState -Status "complete" -Iteration $i -Message "All stories complete."
        Write-Host ""
        Write-Host "Ralph completed all tasks at iteration $i."
        exit 0
    }

    if (($output -join "`n") -match "<promise>BLOCKED</promise>") {
        Write-GoalState -Status "blocked" -Iteration $i -Message "OpenCode reported a blocker."
        Write-Host ""
        Write-Host "Ralph is blocked at iteration $i. Check $progressFile and $goalFile."
        exit 2
    }

    Start-Sleep -Seconds 2
}

Write-GoalState -Status "iteration_limit" -Iteration $MaxIterations -Message "Reached max iterations before completion."
Write-Host ""
Write-Host "Ralph reached max iterations ($MaxIterations) without completing all tasks."
Write-Host "Check $progressFile for status."
exit 1
