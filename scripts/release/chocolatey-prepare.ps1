# Points the Chocolatey package in packaging/chocolatey at one GitHub release: the nuspec version and release-notes
# link, and the install script's MSI URL and SHA-256 (read from that release's SHA256SUMS). Edits the files in place;
# run on a CI checkout (.github/workflows/choco-publish.yml), then `choco pack`. docs/release/CHOCOLATEY.md.
#
#   pwsh scripts/release/chocolatey-prepare.ps1 -Tag v0.1.2 -Sha256Sums path/to/SHA256SUMS
param(
  [Parameter(Mandatory)] [string] $Tag,
  [Parameter(Mandatory)] [string] $Sha256Sums
)
$ErrorActionPreference = 'Stop'

if ($Tag -notmatch '^v(\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?)$') { throw "not a release tag: '$Tag' (expected vX.Y.Z or vX.Y.Z-pre)" }
$version = $Matches[1]
$msi = "myxterm-windows-x86_64-$Tag.msi"

$hash = $null
foreach ($line in Get-Content -LiteralPath $Sha256Sums) {
  # sha256sum format: "<64 hex>  <name>" (a "*" before the name marks binary mode).
  if ($line -match '^([0-9a-fA-F]{64}) [ *](.+)$' -and $Matches[2].Trim() -eq $msi) {
    if ($hash) { throw "$msi is listed twice in $Sha256Sums" }
    $hash = $Matches[1].ToLowerInvariant()
  }
}
if (-not $hash) { throw "$msi is not in $Sha256Sums" }

$root = Join-Path $PSScriptRoot '../../packaging/chocolatey'
function Set-Once([string] $path, [string] $pattern, [string] $replacement) {
  $text = [IO.File]::ReadAllText($path)
  $n = ([regex]::Matches($text, $pattern)).Count
  if ($n -ne 1) { throw "expected one match of '$pattern' in $path, found $n" }
  [IO.File]::WriteAllText($path, [regex]::Replace($text, $pattern, $replacement), [Text.UTF8Encoding]::new($false))
}

$nuspec = Join-Path $root 'myxterm.nuspec'
Set-Once $nuspec '<version>[^<]*</version>' "<version>$version</version>"
Set-Once $nuspec '<releaseNotes>[^<]*</releaseNotes>' "<releaseNotes>https://github.com/adramelech/MyXterm/releases/tag/$Tag</releaseNotes>"

$install = Join-Path $root 'tools/chocolateyinstall.ps1'
Set-Once $install "url64bit(\s*)= '[^']*'" "url64bit`$1= 'https://github.com/adramelech/MyXterm/releases/download/$Tag/$msi'"
Set-Once $install "checksum64(\s*)= '[^']*'" "checksum64`$1= '$hash'"

Write-Output "Chocolatey package: myxterm $version, $msi, sha256 $hash"
