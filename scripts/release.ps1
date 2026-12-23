# Releases Kasana for Windows: .\scripts\release.ps1 0.2.3 -Notes "Line one", "Line two"
# Bumps the version, writes the changelog section, checks, commits and pushes main.
# GitHub then builds the installer and installed copies update from it.
param(
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    [Parameter(Mandatory)][string[]]$Notes
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location (Split-Path $PSScriptRoot)

if ((git branch --show-current) -ne 'main') { throw 'releases are cut from main' }
if (git status --porcelain) { throw 'commit or stash your changes first' }
git pull --ff-only

$cargo = Get-Content Cargo.toml -Raw
$cargo = [regex]::Replace($cargo, '(\[workspace\.package\]\s*\nversion = ")[^"]+', "`${1}$Version")
Set-Content Cargo.toml $cargo -NoNewline

$section = "## $Version`n`n### Changed`n`n" + (($Notes | ForEach-Object { "- $_" }) -join "`n") + "`n`n"
$log = Get-Content CHANGELOG.md -Raw
$first = $log.IndexOf("`n## ") + 1
if ($log -notmatch "(?m)^## $([regex]::Escape($Version))\s*$") {
    Set-Content CHANGELOG.md $log.Insert($first, $section) -NoNewline
}

cargo update --workspace
cargo check --workspace --all-targets --locked
cargo test --workspace --locked

git commit -am "chore(kasana): release $Version"
git push origin main
