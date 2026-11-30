<#
.SYNOPSIS
    Makes two copies of the sample memory folder that share one remote, for the walk of sync:
    target/walk-sync/here, target/walk-sync/there and target/walk-sync/remote.git.

.DESCRIPTION
    Removes target/walk-sync when it is there, copies sample/ to target/walk-sync/seed, makes it
    a git folder with one commit, clones it bare into target/walk-sync/remote.git, then clones
    that remote into target/walk-sync/here and target/walk-sync/there. Each clone gets a name
    and an address for its commits, commit.gpgsign=false and core.autocrlf=false, set in the
    clone only (no setting outside the copies is changed). The remote is a folder, never the
    network. Prints "sample ready: target/walk-sync" as its last line. Run twice, it starts
    clean again. sample/ itself is only read.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts/walk_sync.ps1

.NOTES
    Plain ASCII, Windows PowerShell 5.1 compatible. Exit code 0 = ready, 1 = a step failed.
#>
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$from = Join-Path $root 'sample'
$walk = Join-Path $root 'target/walk-sync'
$seed = Join-Path $walk 'seed'

if (-not (Test-Path -LiteralPath $from -PathType Container)) {
    Write-Host ('no sample folder at {0}' -f $from)
    exit 1
}
if (Test-Path -LiteralPath $walk) { Remove-Item -LiteralPath $walk -Recurse -Force }
New-Item -ItemType Directory -Path $seed -Force | Out-Null
Copy-Item -Path (Join-Path $from '*') -Destination $seed -Recurse -Force

$ErrorActionPreference = 'Continue'

# One git call; the walk stops with its words when it fails.
function Invoke-Git([string] $what, [string[]] $arguments) {
    & git @arguments
    if ($LASTEXITCODE -ne 0) { Write-Host ('{0} failed' -f $what); exit 1 }
}

# A copy's own settings: a name for its commits, the bytes kept as they are.
function Set-Clone([string] $dir) {
    Invoke-Git 'git config' @('-C', $dir, 'config', 'user.name', 'sample')
    Invoke-Git 'git config' @('-C', $dir, 'config', 'user.email', 'sample@example.invalid')
    Invoke-Git 'git config' @('-C', $dir, 'config', 'commit.gpgsign', 'false')
    Invoke-Git 'git config' @('-C', $dir, 'config', 'core.autocrlf', 'false')
}

Invoke-Git 'git init' @('-C', $seed, 'init', '-q')
Set-Clone $seed
Invoke-Git 'git add' @('-C', $seed, 'add', '-A')
Invoke-Git 'git commit' @('-C', $seed, 'commit', '-q', '-m', 'the sample, as the repository holds it')
Invoke-Git 'git clone --bare' @('-C', $walk, 'clone', '-q', '--bare', 'seed', 'remote.git')
foreach ($name in 'here', 'there') {
    Invoke-Git 'git clone' @('-C', $walk, 'clone', '-q', '-c', 'core.autocrlf=false', 'remote.git', $name)
    Set-Clone (Join-Path $walk $name)
}
Remove-Item -LiteralPath $seed -Recurse -Force

Write-Host 'sample ready: target/walk-sync'
exit 0
