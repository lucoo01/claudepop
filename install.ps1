# Claudepop installer (thin wrapper).
#
# All the real logic lives in the executable so it can be unit-tested and reused
# on other platforms. This script only:
#   1. finds the built binary
#   2. registers the hooks
#   3. makes sure the daemon starts with the user's session
#
# Run:  powershell -ExecutionPolicy Bypass -File install.ps1
#       powershell -ExecutionPolicy Bypass -File install.ps1 -Uninstall

[CmdletBinding()]
param(
    [switch]$Uninstall,
    [switch]$NoAutostart,
    # Path to the executable; defaults to the release build in this repo.
    [string]$Exe
)

$ErrorActionPreference = 'Stop'

function Resolve-Exe {
    param([string]$Given)
    if ($Given) {
        if (-not (Test-Path $Given)) { throw "找不到可执行文件：$Given" }
        return (Resolve-Path $Given).Path
    }
    $candidates = @(
        (Join-Path $PSScriptRoot 'target\release\claudepop.exe'),
        (Join-Path $PSScriptRoot 'src-tauri\target\release\claudepop.exe'),
        (Join-Path $PSScriptRoot 'target\debug\claudepop.exe'),
        (Join-Path $PSScriptRoot 'src-tauri\target\debug\claudepop.exe')
    )
    foreach ($c in $candidates) {
        if (Test-Path $c) { return (Resolve-Path $c).Path }
    }
    throw "找不到 claudepop.exe。请先运行 `npm run tauri:build`，或用 -Exe 指定路径。"
}

$exePath = Resolve-Exe -Given $Exe
Write-Host "可执行文件：$exePath" -ForegroundColor Cyan

if ($Uninstall) {
    & $exePath uninstall
    if ($LASTEXITCODE -ne 0) { throw "卸载 hooks 失败" }

    $runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
    if (Test-Path $runKey) {
        Remove-ItemProperty -Path $runKey -Name 'Claudepop' -ErrorAction SilentlyContinue
    }
    Write-Host "已移除 hooks 与开机自启。托盘进程若还在运行，请手动退出。" -ForegroundColor Yellow
    exit 0
}

& $exePath install
if ($LASTEXITCODE -ne 0) { throw "写入 hooks 失败" }

if (-not $NoAutostart) {
    $runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
    if (-not (Test-Path $runKey)) { New-Item -Path $runKey -Force | Out-Null }
    # Quoted because the path may contain spaces.
    Set-ItemProperty -Path $runKey -Name 'Claudepop' -Value "`"$exePath`""
    Write-Host "已注册开机自启（HKCU Run）。" -ForegroundColor Cyan
}

# Start it now so the first notification works without a re-login.
if (-not (Get-Process -Name 'claudepop' -ErrorAction SilentlyContinue)) {
    Start-Process -FilePath $exePath -ArgumentList 'daemon' -WindowStyle Hidden
    Start-Sleep -Milliseconds 400
}

Write-Host ""
Write-Host "完成。" -ForegroundColor Green
Write-Host "重启 Claude Code 会话使 hooks 生效（hooks 只对新会话加载）。"
Write-Host "自检：`"$exePath`" status"
Write-Host "预览样式：`"$exePath`" demo"
