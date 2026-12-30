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

# Stop running elephost.exe so Windows does not lock the file during update
Get-Process -Name "elephost" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 300

$TempExe = "$ExePath.tmp"
if (Get-Command curl.exe -ErrorAction SilentlyContinue) {
    & curl.exe -fsSL $Url -o $TempExe
    if ($LASTEXITCODE -ne 0) {
        Remove-Item $TempExe -Force -ErrorAction SilentlyContinue
        throw "Download failed (curl exit $LASTEXITCODE). Make sure Release $Version exists on GitHub."
    }
} else {
    Invoke-WebRequest -Uri $Url -OutFile $TempExe -UseBasicParsing
}

if (-not (Test-Path $TempExe) -or (Get-Item $TempExe).Length -eq 0) {
    Remove-Item $TempExe -Force -ErrorAction SilentlyContinue
    throw "Download failed: $TempExe is missing or empty."
}

Move-Item -Path $TempExe -Destination $ExePath -Force

$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($UserPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallDir", "User")
    $env:Path = "$env:Path;$InstallDir"
}

function Test-RuntimeInstalled {
    param([string[]]$Commands, [string[]]$ExtraDirs)
    foreach ($cmd in $Commands) {
        if (Get-Command $cmd -ErrorAction SilentlyContinue) { return $true }
    }
    foreach ($dir in $ExtraDirs) {
        if (Test-Path $dir) { return $true }
    }
    return $false
}

Write-Host "`nChecking local server runtimes (PHP, MySQL/MariaDB, Nginx, Apache)..." -ForegroundColor Cyan
$hasWinget = [bool](Get-Command winget -ErrorAction SilentlyContinue)

$runtimes = @(
    @{ Name = "PHP";     Cmds = @("php");               Dirs = @("C:\php", "C:\laragon\bin\php", "C:\xampp\php");     WingetId = "PHP.PHP.8.3" },
    @{ Name = "MySQL/MariaDB"; Cmds = @("mysqld","mariadbd"); Dirs = @("C:\laragon\bin\mysql", "C:\xampp\mysql");    WingetId = "MariaDB.Server" },
    @{ Name = "Nginx";   Cmds = @("nginx");             Dirs = @("C:\laragon\bin\nginx");                             WingetId = "nginxinc.nginx" },
    @{ Name = "Apache";  Cmds = @("httpd");             Dirs = @("C:\laragon\bin\apache", "C:\xampp\apache");         WingetId = "ApacheLounge.httpd" }
)

foreach ($rt in $runtimes) {
    if (Test-RuntimeInstalled -Commands $rt.Cmds -ExtraDirs $rt.Dirs) {
        Write-Host "  [OK] $($rt.Name) already detected." -ForegroundColor Green
    } elseif ($hasWinget) {
        Write-Host "  [MISSING] $($rt.Name) not found. Installing via winget ($($rt.WingetId))..." -ForegroundColor Yellow
        try {
            winget install --id $rt.WingetId --silent --accept-package-agreements --accept-source-agreements
        } catch {
            Write-Host "  [WARN] Could not auto-install $($rt.Name) via winget: $_" -ForegroundColor DarkYellow
        }
    } else {
        Write-Host "  [MISSING] $($rt.Name) not found (install winget or place binary in $env:USERPROFILE\elephost\bin)." -ForegroundColor Yellow
    }
}

Write-Host "`nElephost installed to $ExePath! Run 'elephost init' now." -ForegroundColor Green