# Run with PowerShell 7. Only stage tracked project data, never a working save directory.
param([switch]$Offline)
$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
$stage = $null
try {
    $flags = @('build','--locked','--release','--bins','-p','project03')
    if ($Offline) { $flags += '--offline' }
    cargo @flags
    if ($LASTEXITCODE) { throw 'Build failed' }
    $app = New-Item -ItemType Directory -Force 'dist/Project03'
    $stage = New-Item -ItemType Directory (Join-Path 'dist' ('.bundle-' + [guid]::NewGuid()))
    $zip = Join-Path $pwd 'dist/Project03-Windows-x64.zip'
    $assets = @(git -c core.quotepath=false ls-files -- 'projects/03/assets/')
    if ($LASTEXITCODE -or !$assets.Count) { throw 'Missing project data' }
    foreach ($path in $assets) {
        if ($path -notmatch '\.(json|mota|png|wav|ttf|ttc)$') { throw "Review asset: $path" }
        $out = Join-Path $stage.FullName $path.Substring('projects/03/'.Length)
        New-Item -ItemType Directory -Force (Split-Path $out) | Out-Null
        Copy-Item -LiteralPath $path -Destination $out
    }
    Copy-Item -LiteralPath 'target/release/play.exe','target/release/studio.exe','docs/v3/Play.txt' -Destination $stage.FullName
    $files = @(Get-ChildItem -LiteralPath $stage.FullName | ForEach-Object FullName)
    Compress-Archive -LiteralPath $files -DestinationPath $zip -CompressionLevel Optimal -Force
    Copy-Item -LiteralPath $files -Destination $app.FullName -Recurse -Force
    Get-FileHash -Algorithm SHA256 $zip
} finally {
    if ($stage) { Remove-Item -LiteralPath $stage.FullName -Recurse -Force }
    Pop-Location
}
