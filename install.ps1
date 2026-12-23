# Claudepop installer.
#
# All hook-management logic lives in the executable so it can be unit-tested and
# reused on other platforms. This script:
#   1. locates the built binary
#   2. installs it to a stable location (never `target/`, which `cargo clean`
#      deletes — hooks pointing there would break on the next rebuild)
#   3. registers hooks and autostart against the installed copy
#
# Run:  powershell -ExecutionPolicy Bypass -File install.ps1
#       powershell -ExecutionPolicy Bypass -File install.ps1 -FromRelease
#       powershell -ExecutionPolicy Bypass -File install.ps1 -Uninstall

[CmdletBinding()]
param(
    [switch]$Uninstall,
    [switch]$NoAutostart,
    # Download a published release instead of using a local build.
    [switch]$FromRelease,
    # Release tag to download (default: latest). Accepts "v0.1.0" or "0.1.0".
    [string]$Version = 'latest',
    # Skip copying; register hooks against this path as-is.
    [string]$Exe,
    # Override the install directory.
    [string]$InstallDir
)

$ErrorActionPreference = 'Stop'

# The executable writes UTF-8. Windows PowerShell decodes a child process's
# output using [Console]::OutputEncoding, which defaults to the legacy code page
# (936/GBK here) — so UTF-8 bytes would be re-encoded as garbage. Setting both
# sides to UTF-8 keeps Chinese output readable.
try {
    [Console]::OutputEncoding = [System.Text.Encoding]::UTF8
    $OutputEncoding = [System.Text.Encoding]::UTF8
} catch {
    # Non-interactive host without a console: harmless to skip.
}

function Resolve-SourceExe {
    param([string]$Given, [switch]$Quiet)
    if ($Given) {
        if (-not (Test-Path $Given)) { throw "找不到可执行文件：$Given" }
        return (Resolve-Path $Given).Path
    }
    $candidates = @(
        (Join-Path $PSScriptRoot 'src-tauri\target\release\claudepop.exe'),
        (Join-Path $PSScriptRoot 'target\release\claudepop.exe'),
        (Join-Path $PSScriptRoot 'src-tauri\target\debug\claudepop.exe'),
        (Join-Path $PSScriptRoot 'target\debug\claudepop.exe')
    )
    foreach ($c in $candidates) {
        if (Test-Path $c) { return (Resolve-Path $c).Path }
    }
    if ($Quiet) { return $null }
    throw "找不到 claudepop.exe。请先运行 `npm run tauri:build`，或用 -Exe 指定路径，或加 -FromRelease 下载已发布版本。"
}

# Download a release asset. Used by -FromRelease and whenever no local build
# exists (the one-line install runs from a temp directory, so this is the path).
function Get-ReleaseExe {
    param([string]$Tag)
    $repo = 'lucoo01/claudepop'
    if ($Tag -and $Tag -ne 'latest') {
        $clean = $Tag.TrimStart('v')
        $url = "https://github.com/$repo/releases/download/v$clean/claudepop.exe"
    } else {
        $url = "https://github.com/$repo/releases/latest/download/claudepop.exe"
    }
    $tmp = Join-Path ([System.IO.Path]::GetTempPath()) "claudepop-$([guid]::NewGuid().ToString('N')).exe"
    Write-Host "下载：$url" -ForegroundColor Cyan
    try {
        Invoke-WebRequest -Uri $url -OutFile $tmp -UseBasicParsing
    } catch {
        throw "下载失败：$url`n$($_.Exception.Message)"
    }
    return $tmp
}

function Get-InstallDir {
    param([string]$Given)
    if ($Given) { return $Given }
    return (Join-Path $env:LOCALAPPDATA 'Programs\Claudepop')
}

$installDir = Get-InstallDir -Given $InstallDir
$installedExe = Join-Path $installDir 'claudepop.exe'

if ($Uninstall) {
    # Prefer the installed copy, since its hooks are the ones registered.
    $target = if (Test-Path $installedExe) { $installedExe } else { Resolve-SourceExe -Given $Exe }
    & $target uninstall
    if ($LASTEXITCODE -ne 0) { throw "卸载 hooks 失败" }

    $runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
    if (Test-Path $runKey) {
        Remove-ItemProperty -Path $runKey -Name 'Claudepop' -ErrorAction SilentlyContinue
    }

    Get-Process -Name 'claudepop' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    # The binary must not be deleted while a process still holds it.
    Start-Sleep -Milliseconds 500
    $shortcut = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Claudepop.lnk'
    if (Test-Path $shortcut) {
        Remove-Item -Path $shortcut -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path $installDir) {
        Remove-Item -Path $installDir -Recurse -Force -ErrorAction SilentlyContinue
    }

    Write-Host "已移除 hooks、开机自启、桌面快捷方式与安装目录。" -ForegroundColor Yellow
    Write-Host "用户配置保留在 $env:APPDATA\claudepop（如需彻底清理请手动删除）。"
    exit 0
}

$downloaded = $false
$source = Resolve-SourceExe -Given $Exe -Quiet
if ($FromRelease -or -not $source) {
    $source = Get-ReleaseExe -Tag $Version
    $downloaded = $true
}
Write-Host "源可执行文件：$source" -ForegroundColor Cyan

# Copy to a stable location unless we are already running from it.
if ($source -ne $installedExe) {
    New-Item -ItemType Directory -Path $installDir -Force | Out-Null
    # A running daemon locks the file; stop it before replacing.
    Get-Process -Name 'claudepop' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 400
    Copy-Item -Path $source -Destination $installedExe -Force
    Write-Host "已安装到：$installedExe" -ForegroundColor Cyan
}

if ($downloaded -and (Test-Path $source)) {
    Remove-Item -Path $source -Force -ErrorAction SilentlyContinue
}

& $installedExe install
# `$LASTEXITCODE` is unreliable for a GUI-subsystem binary: it can still hold a
# previous native call's value. Ask the tool what it registered instead.
& $installedExe status | Out-Null
if ($LASTEXITCODE -ne 0) {
    Write-Warning "hooks 可能未正确写入，请检查：`"$installedExe`" status"
}

if (-not $NoAutostart) {
    $runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
    if (-not (Test-Path $runKey)) { New-Item -Path $runKey -Force | Out-Null }
    # Quoted because the path may contain spaces.
    Set-ItemProperty -Path $runKey -Name 'Claudepop' -Value "`"$installedExe`""
    Write-Host "已注册开机自启（HKCU Run）。" -ForegroundColor Cyan
}

$desktop = [Environment]::GetFolderPath('Desktop')
if ($desktop) {
    $shortcut = Join-Path $desktop 'Claudepop.lnk'
    $shell = New-Object -ComObject WScript.Shell
    $lnk = $shell.CreateShortcut($shortcut)
    $lnk.TargetPath = $installedExe
    $lnk.Arguments = '--settings'
    $lnk.WorkingDirectory = $installDir
    $lnk.IconLocation = "$installedExe,0"
    $lnk.Save()
    Write-Host "已创建桌面快捷方式：$shortcut" -ForegroundColor Cyan
}

if (-not (Get-Process -Name 'claudepop' -ErrorAction SilentlyContinue)) {
    Start-Process -FilePath $installedExe -ArgumentList 'daemon' -WindowStyle Hidden
    Start-Sleep -Milliseconds 600
}

Write-Host ""
Write-Host "完成。" -ForegroundColor Green
Write-Host "重启 Claude Code 会话使 hooks 生效（hooks 只对新会话加载）。"
Write-Host "自检：`"$installedExe`" status"
Write-Host "预览样式：`"$installedExe`" demo"
