# PowerShell 7. Rebuild the assets and example recordings in a clean directory.
param(
    [string]$Archive = (Join-Path $HOME 'Downloads/51.zip'),
    [switch]$Offline
)
$ErrorActionPreference = 'Stop'
$Archive = (Resolve-Path -LiteralPath $Archive).Path
Push-Location (Join-Path $PSScriptRoot '..')
$stage = $null
try {
    $app = New-Item -ItemType Directory -Force 'dist/Tower50'
    $stage = New-Item -ItemType Directory (Join-Path 'dist' ('.tower50-' + [guid]::NewGuid()))
    $assets = Join-Path $stage.FullName 'assets'
    python -X utf8 projects/50/tools/import51.py $Archive --out $assets
    if ($LASTEXITCODE) { throw 'Could not import the supplied 51.zip' }

    $flags = @('build', '--locked', '--release', '-p', 'tower50')
    if ($Offline) { $flags += '--offline' }
    cargo @flags
    if ($LASTEXITCODE) { throw 'Build failed' }
    Copy-Item -LiteralPath 'target/release/tower50.exe', 'projects/50/Play.txt' -Destination $stage.FullName
    Set-Content -LiteralPath (Join-Path $stage.FullName '2x.cmd') -Encoding ascii -Value '@start "" "%~dp0tower50.exe" --zoom 2'
    $player = Join-Path $stage.FullName 'tower50.exe'
    $check = & $player --check 2>&1 | Out-String
    if ($LASTEXITCODE -or $check -notmatch '51 maps, .*640x422 render OK') { throw "Map check failed: $check" }
    Write-Host $check.Trim()
    $examples = New-Item -ItemType Directory (Join-Path $stage.FullName 'replays')
    foreach ($route in @(
        @{ Source = 'first10'; Name = '01-前十层'; Steps = 1371 },
        @{ Source = 'pure-ne'; Name = '02-纯净版普通结局'; Steps = 5706 },
        @{ Source = 'pure-te'; Name = '03-纯净版真结局'; Steps = 5663 }
    )) {
        $walk = 'projects/50/routes/' + $route.Source + '.walk'
        $dest = Join-Path $examples.FullName ($route.Name + '.mtr50')
        $result = & $player --walk $walk --record $dest 2>&1 | Out-String
        if ($LASTEXITCODE -or $result -notmatch "(?m)^$($route.Steps) steps; replay OK" -or !(Test-Path -LiteralPath $dest)) {
            throw "Recording failed for ${walk}: $result"
        }
        $read = & $player --check --replay $dest 2>&1 | Out-String
        if ($LASTEXITCODE -or $read -notmatch "(?m)^$($route.Steps) steps; 1 branches; recording OK") {
            throw "Recording readback failed for ${dest}: $read"
        }
        Write-Host "$($route.Name): $($route.Steps) steps; replay OK"
    }

    # Package the clean stage, not the playable directory (which can contain saves).
    $files = @(Get-ChildItem -LiteralPath $stage.FullName | ForEach-Object FullName)
    $zip = Join-Path $pwd 'dist/Tower50-Windows-x64.zip'
    Compress-Archive -LiteralPath $files -DestinationPath $zip -CompressionLevel Optimal -Force
    Copy-Item -LiteralPath $files -Destination $app.FullName -Recurse -Force
    Get-FileHash -Algorithm SHA256 $zip
} finally {
    if ($stage) { Remove-Item -LiteralPath $stage.FullName -Recurse -Force }
    Pop-Location
}
