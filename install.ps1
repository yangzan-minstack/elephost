$ErrorActionPreference = "Stop"

$Repo = if ($env:ELEPHOST_REPO) { $env:ELEPHOST_REPO } else { "yangzan-minstack/elephost" }
$Version = if ($env:ELEPHOST_VERSION) { $env:ELEPHOST_VERSION } else { "latest" }
$InstallDir = Join-Path $env:LOCALAPPDATA "elephost\bin"
$ExePath = Join-Path $InstallDir "elephost.exe"

$Asset = "elephost-windows-x86_64.exe"
$Url = if ($Version -eq "latest") {
    "https://github.com/$Repo/releases/latest/download/$Asset"
} else {
    "https://github.com/$Repo/releases/download/$Version/$Asset"
}

Write-Host "Installing Elephost (.exe) to $ExePath..." -ForegroundColor Cyan
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Invoke-WebRequest -Uri $Url -OutFile $ExePath

$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($UserPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallDir", "User")
    $env:Path = "$env:Path;$InstallDir"
}

Write-Host "✔ Elephost installed! Restart your terminal or run 'elephost init' now." -ForegroundColor Green
