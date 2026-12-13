# Convenience wrapper: remove Claudepop's hooks and autostart entry.
# Equivalent to: powershell -File install.ps1 -Uninstall

[CmdletBinding()]
param()

$install = Join-Path $PSScriptRoot 'install.ps1'
if (-not (Test-Path $install)) {
    throw "缺少 install.ps1，与本脚本应位于同一目录。"
}
& $install -Uninstall
