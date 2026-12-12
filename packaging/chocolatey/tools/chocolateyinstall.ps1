$ErrorActionPreference = 'Stop'

# The official per-machine MSI from the GitHub release; nothing is embedded in the package. URL and checksum are set
# for each release by scripts/release/chocolatey-prepare.ps1 (the SHA-256 comes from the release's SHA256SUMS).
$packageArgs = @{
  packageName    = $env:ChocolateyPackageName
  fileType       = 'msi'
  url64bit       = 'https://github.com/adramelech/MyXterm/releases/download/v0.1.2/myxterm-windows-x86_64-v0.1.2.msi'
  checksum64     = '43cae22860127460d0d7565fb5f3f621aebd865258de5d64087e8f570a11796f'
  checksumType64 = 'sha256'
  softwareName   = 'MyXterm'
  silentArgs     = "/qn /norestart /l*v `"$($env:TEMP)\$($env:ChocolateyPackageName).$($env:ChocolateyPackageVersion).MsiInstall.log`""
  validExitCodes = @(0, 3010, 1641)
}

Install-ChocolateyPackage @packageArgs
