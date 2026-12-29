$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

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

Write-Host "Installing Elephost (.exe) from $Url..." -ForegroundColor Cyan
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

if (Get-Command curl.exe -ErrorAction SilentlyContinue) {
    & curl.exe -fsSL $Url -o $ExePath
    if ($LASTEXITCODE -ne 0) {
        throw "Download failed (curl exit $LASTEXITCODE). Make sure Release $Version exists on GitHub."
    }
} else {
    Invoke-WebRequest -Uri $Url -OutFile $ExePath -UseBasicParsing
}

if (-not (Test-Path $ExePath) -or (Get-Item $ExePath).Length -eq 0) {
    throw "Download failed: $ExePath is missing or empty."
}

$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($UserPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallDir", "User")
    $env:Path = "$env:Path;$InstallDir"
}

Write-Host "Elephost installed to $ExePath! Run 'elephost init' now." -ForegroundColor Green