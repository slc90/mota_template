param([switch]$Offline)
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
$stage = $null
try {
    $flags = @('build', '--release', '--locked', '-j', '8')
    if ($Offline) { $flags += '--offline' }
    & cargo @flags
    if ($LASTEXITCODE -ne 0) { throw 'Release build failed' }
    $dist = Join-Path $PWD 'dist'
    $app = Join-Path $dist 'Duskbell'
    New-Item -ItemType Directory -Force $app | Out-Null
    $stage = New-Item -ItemType Directory (Join-Path $dist ([guid]::NewGuid().ToString()))
    Copy-Item target/release/duskbell.exe -Destination $stage.FullName
    Copy-Item assets,README.md,docs -Destination $stage.FullName -Recurse
    foreach ($entry in @{'Viewer'='--viewer';'Starter'='--tower=starter';'Silent'='--silent'}.GetEnumerator()) {
        $file = Join-Path $stage.FullName ($entry.Name + '.cmd')
        Set-Content -LiteralPath $file -Value ('@start "" "%~dp0duskbell.exe" ' + $entry.Value) -Encoding ascii
    }
    # Package clean inputs only. A previous player's files must never ship, even on a rebuild.
    $zip = Join-Path $dist 'Duskbell-Windows-x64.zip'
    $files = @('duskbell.exe','Starter.cmd','Viewer.cmd','Silent.cmd','assets','docs','README.md')
    Push-Location $stage.FullName
    try {
        Compress-Archive -LiteralPath $files -CompressionLevel Optimal -DestinationPath $zip -Force
        Copy-Item -LiteralPath $files -Destination $app -Recurse -Force
    }
    finally { Pop-Location }
    Get-FileHash $zip -Algorithm SHA256
} finally {
    Pop-Location
    if ($stage) { Remove-Item -LiteralPath $stage.FullName -Recurse -Force }
}
