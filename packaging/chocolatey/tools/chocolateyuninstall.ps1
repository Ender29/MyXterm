$ErrorActionPreference = 'Stop'

# Removes the MSI through Windows Installer by its product code (from the Installed apps entry). Settings, saved
# sessions and credentials of the user are never touched (docs/release/WINDOWS_INSTALLER.md, "Uninstall keeps your data").
$packageArgs = @{
  packageName    = $env:ChocolateyPackageName
  softwareName   = 'MyXterm'
  fileType       = 'msi'
  silentArgs     = '/qn /norestart'
  validExitCodes = @(0, 3010, 1605, 1614, 1641)
}

[array]$key = Get-UninstallRegistryKey -SoftwareName $packageArgs['softwareName'] |
  Where-Object { $_.DisplayName -eq 'MyXterm' }

if ($key.Count -eq 1) {
  $packageArgs['silentArgs'] = "$($key[0].PSChildName) $($packageArgs['silentArgs'])"
  # For MSI uninstalls Chocolatey runs msiexec /x itself; file must stay empty.
  $packageArgs['file'] = ''
  Uninstall-ChocolateyPackage @packageArgs
} elseif ($key.Count -eq 0) {
  Write-Warning "$($packageArgs['packageName']) has already been uninstalled by other means."
} else {
  Write-Warning "$($key.Count) matches found for MyXterm; not uninstalling to avoid removing the wrong program."
  $key | ForEach-Object { Write-Warning "- $($_.DisplayName) $($_.DisplayVersion) ($($_.PSChildName))" }
}
