# Run with PowerShell 7. Only stage tracked project data, never a working save directory.
param([switch]$Offline)
$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
$stage = $null
try {
    $flags = @('build','--locked','--release','--bins','-p','project04')
    if ($Offline) { $flags += '--offline' }
    cargo @flags
    if ($LASTEXITCODE) { throw 'Build failed' }
    $app = New-Item -ItemType Directory -Force 'dist/Project04'
    $stage = New-Item -ItemType Directory (Join-Path 'dist' ('.bundle-' + [guid]::NewGuid()))
    $zip = Join-Path $pwd 'dist/Project04-Windows-x64.zip'
    $assets = @(git -c core.quotepath=false ls-files -- 'projects/04/assets/')
    if ($LASTEXITCODE -or !$assets.Count) { throw 'Missing project data' }
    foreach ($path in $assets) {
        if ($path -notmatch '\.(json|mota|png|wav|ttf|ttc)$') { throw "Review asset: $path" }
        $out = Join-Path $stage.FullName $path.Substring('projects/04/'.Length)
        New-Item -ItemType Directory -Force (Split-Path $out) | Out-Null
        Copy-Item -LiteralPath $path -Destination $out
    }
    Copy-Item -LiteralPath 'target/release/night.exe','target/release/post-explorer.exe','docs/v4/Play.txt' -Destination $stage.FullName
    # Curated action-only recordings. Never glob the current user's replays.
    $examples = New-Item -ItemType Directory (Join-Path $stage.FullName 'examples')
    Copy-Item -LiteralPath 'docs/v4/Lumi.mtr','docs/v4/Fork.mtr' -Destination $examples.FullName
    $files = @(Get-ChildItem -LiteralPath $stage.FullName | ForEach-Object FullName)
    Compress-Archive -LiteralPath $files -DestinationPath $zip -CompressionLevel Optimal -Force
    Copy-Item -LiteralPath $files -Destination $app.FullName -Recurse -Force
    Get-FileHash -Algorithm SHA256 $zip
} finally {
    if ($stage) { Remove-Item -LiteralPath $stage.FullName -Recurse -Force }
    Pop-Location
}
