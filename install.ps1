# Ярлык панели в меню «Пуск». Стандартную панель Windows не трогает.
param([switch]$Remove)
$ErrorActionPreference = 'Stop'
$link = Join-Path ([Environment]::GetFolderPath('Programs')) 'Панель управления (Глина).lnk'
if ($Remove) {
    if (Test-Path -LiteralPath $link) { Remove-Item -LiteralPath $link }
    'Ярлык убран'
    return
}
$exe = Join-Path $PSScriptRoot 'claypanel.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "Рядом нет claypanel.exe" }
$s = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
$s.TargetPath = $exe
$s.WorkingDirectory = $PSScriptRoot
$s.Save()
"Ярлык: $link"
