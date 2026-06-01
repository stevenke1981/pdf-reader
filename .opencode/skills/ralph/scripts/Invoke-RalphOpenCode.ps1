param(
    [int]$MaxIterations = 10,
    [string]$Model = "",
    [string]$Agent = "",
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
$repoRoot = Resolve-Path (Join-Path $skillRoot "..\..\..")
$ralphDir = Join-Path $repoRoot "scripts\ralph"
$prdFile = Join-Path $ralphDir "prd.json"
$progressFile = Join-Path $ralphDir "progress.txt"
$archiveDir = Join-Path $ralphDir "archive"
$lastBranchFile = Join-Path $ralphDir ".last-branch"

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

Write-Host "Starting Ralph for OpenCode. Max iterations: $MaxIterations"

for ($i = 1; $i -le $MaxIterations; $i++) {
    Write-Host ""
    Write-Host "==============================================================="
    Write-Host "  Ralph OpenCode Iteration $i of $MaxIterations"
    Write-Host "==============================================================="

    $prompt = @"
Load and follow the ralph skill.

Run one Ralph iteration in this repository.

Use these files:
- scripts/ralph/prd.json
- scripts/ralph/progress.txt

Contract:
1. Read prd.json and progress.txt.
2. Pick the highest-priority user story where passes is false.
3. Implement exactly that one story.
4. Run the relevant quality checks for this project.
5. If checks pass, commit all story changes with message: feat: [Story ID] - [Story Title].
6. Set that story's passes field to true.
7. Append a progress entry to scripts/ralph/progress.txt.
8. If all stories are complete, reply exactly <promise>COMPLETE</promise>.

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
        Write-Host ""
        Write-Host "Ralph completed all tasks at iteration $i."
        exit 0
    }

    Start-Sleep -Seconds 2
}

Write-Host ""
Write-Host "Ralph reached max iterations ($MaxIterations) without completing all tasks."
Write-Host "Check $progressFile for status."
exit 1
