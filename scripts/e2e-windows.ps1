param([Parameter(Mandatory)][string]$Out)
$ErrorActionPreference = "Stop"

function Clear-Logs {
  Get-ChildItem $env:APPDATA, $env:LOCALAPPDATA -Recurse -Filter app.log -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -match "inappreview" } |
    Remove-Item -Force
}

function Read-Logs {
  $files = Get-ChildItem $env:APPDATA, $env:LOCALAPPDATA -Recurse -Filter app.log -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -match "inappreview" }
  ($files | ForEach-Object { Get-Content $_.FullName -Raw }) -join "`n"
}

function Wait-Log([string]$Marker, [int]$Seconds) {
  $deadline = (Get-Date).AddSeconds($Seconds)
  do {
    Start-Sleep -Seconds 2
    $log = Read-Logs
  } until ($log.Contains($Marker) -or (Get-Date) -gt $deadline)
  Write-Host $log
  $log
}

function Assert-Log([string]$Log, [string[]]$Expected) {
  foreach ($line in $Expected) {
    if (-not $Log.Contains($line)) { throw "missing from the log: $line" }
  }
}

$listing = "E2E listing=ms-windows-store://pdp/?ProductId=9NBLGGH4R315"

Write-Host "--- unpackaged"
$exe = Get-ChildItem "$Out\plain" -Recurse -Filter *.exe |
  Where-Object { $_.Name -notmatch "setup|unins" } | Select-Object -First 1
if (-not $exe) { throw "no executable in $Out\plain" }
Clear-Logs
$app = Start-Process $exe.FullName -WorkingDirectory $exe.DirectoryName -PassThru
$log = Wait-Log "E2E done=true" 120
Stop-Process -Id $app.Id -Force
Assert-Log $log @(
  "E2E available=false",
  $listing,
  "E2E request1=ERR_IN_APP_REVIEW_NOT_AVAILABLE",
  "E2E request4=ERR_IN_APP_REVIEW_NOT_AVAILABLE",
  "E2E done=true"
)

Write-Host "--- packaged"
$msix = Get-ChildItem "$Out\msix" -Recurse -Filter *.msix | Select-Object -First 1
if (-not $msix) { throw "no MSIX in $Out\msix" }
$layout = "$Out\layout"
$makeappx = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" |
  Sort-Object FullName | Select-Object -Last 1
if (-not $makeappx) { throw "no makeappx.exe in the Windows SDK" }
& $makeappx.FullName unpack /p $msix.FullName /d $layout /o
if ($LASTEXITCODE -ne 0) { throw "makeappx could not unpack the MSIX" }
$unlock = "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock"
New-Item $unlock -Force | Out-Null
Set-ItemProperty $unlock AllowDevelopmentWithoutDevLicense 1 -Type DWord
Write-Host "registering the package"
Add-AppxPackage -Register "$layout\AppxManifest.xml"
[xml]$manifest = Get-Content "$layout\AppxManifest.xml"
$package = Get-AppxPackage -Name $manifest.Package.Identity.Name
if (-not $package) { throw "the package did not register" }
$entry = @($manifest.Package.Applications.Application)[0]
Clear-Logs
Write-Host "starting the packaged app"
$command = "Invoke-CommandInDesktopPackage -PackageFamilyName '$($package.PackageFamilyName)' -AppId '$($entry.Id)' -Command '$layout\$($entry.Executable)'"
$launcher = Start-Process powershell.exe -ArgumentList "-NoProfile", "-Command", "`"$command`"" -PassThru -NoNewWindow
$log = Wait-Log "E2E done=true" 180
Get-Process | Where-Object { $_.Path -and $_.Path.StartsWith($layout) } | Stop-Process -Force
Stop-Process -Id $launcher.Id -Force -ErrorAction SilentlyContinue
Remove-AppxPackage $package.PackageFullName
Assert-Log $log @("E2E available=true", $listing)
