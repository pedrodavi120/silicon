$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$version = (Get-Content VERSION.txt -Raw).Trim()
Expand-Archive silicon.zip -DestinationPath dist-release
foreach ($line in Get-Content SHA256SUMS.txt) {
    $hash, $name = $line -split '  '
    $path = if ($name -eq 'silicon.zip') { $name } else { "dist-release/$name" }
    if ((Get-FileHash $path).Hash -ne $hash) { throw "Hash inválido para $name" }
}
$cli = '.\dist-release\silicon-cli-win-x64.exe'
if ((& $cli version | Out-String) -notlike "*v$version *") { throw 'Versão divergente da CLI' }
& $cli info
& $cli bench workloads
& $cli stress --seconds 1 --threads 2 --ram-mb 32 --multi-pattern
$iscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
if (!(Test-Path $iscc)) {
    choco install innosetup --yes --no-progress
}
& $iscc /Qp installer\silicon.iss
$setup = ".\dist-installer\silicon-Setup-v$version-x64.exe"
(Get-FileHash $setup).Hash.ToLower() + "  " + (Split-Path $setup -Leaf) | Out-File SHA256SUMS.txt -Encoding ascii -Append
$dest = Join-Path $env:RUNNER_TEMP 'silicon-test'
function Invoke-Installer($exe, $options) {
    $proc = Start-Process $exe -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART $options" -PassThru -Wait
    if ($proc.ExitCode -ne 0) { throw "$exe retornou $($proc.ExitCode)" }
}
Invoke-Installer $setup "/MERGETASKS=!pawnio,!desktopicon /DIR=`"$dest`""
try {
    foreach ($name in 'silicon.exe','silicon_engine.dll','LEIA-ME.txt') {
        if ((Get-FileHash "$dest/$name").Hash -ne (Get-FileHash "dist-release/$name").Hash) { throw $name }
    }
    $app = Start-Process "$dest/silicon.exe" -PassThru
    try {
        for ($i=0; $i -lt 60; $i++) {
            Start-Sleep 1
            $app.Refresh()
            if ($app.HasExited) { throw "Saída inesperada: $($app.ExitCode)" }
            if ($app.MainWindowTitle -eq 'silicon' -and $app.Responding) { break }
        }
        if ($i -eq 60) { throw "Janela indisponível: $($app.MainWindowTitle)" }
        $second = Start-Process "$dest/silicon.exe" -PassThru
        if (!$second.WaitForExit(15000) -or $second.ExitCode -ne 0) { throw 'Falha de instância única' }
        if (!$app.CloseMainWindow() -or !$app.WaitForExit(30000) -or $app.ExitCode -ne 0) { throw 'Falha ao fechar' }
    } finally {
        if (!$app.HasExited) { $app.Kill() }
    }
} finally {
    Invoke-Installer "$dest/unins000.exe" ''
}
if (Test-Path "$dest/silicon.exe") { throw 'Falha na desinstalação' }
