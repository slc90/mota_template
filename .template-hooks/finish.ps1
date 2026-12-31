#Requires -Version 7.0
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'project.md') -Destination 'README.md' -Force
$guide = Get-Content -LiteralPath 'AGENTS.md' -Raw -Encoding utf8
$guide = ($guide -split '(?m)^## 样板资料', 2)[0].TrimEnd()
[IO.File]::WriteAllText((Resolve-Path -LiteralPath 'AGENTS.md').Path, $guide + "`n")
$ignore = Get-Content -LiteralPath '.gitignore' -Encoding utf8 | Where-Object { $_ -ne '/魔塔样板19301/' }
[IO.File]::WriteAllText((Resolve-Path -LiteralPath '.gitignore').Path, ($ignore -join "`n") + "`n")

# --init 沿用已有工作区的 Git 设置。
if (-not (Test-Path -LiteralPath (Join-Path $PSScriptRoot 'destination.txt'))) { return }

# 在 cargo-generate 复制文件之前，仅对新建的空目录设置本地 Git 配置。
$destination = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'destination.txt') -Raw -Encoding utf8
if (Get-ChildItem -LiteralPath $destination -Force | Select-Object -First 1) {
    throw "目标目录已有内容，无法初始化新塔仓库：$destination"
}

foreach ($key in (git rev-parse --local-env-vars)) {
    if (Test-Path -LiteralPath "Env:$key") { Remove-Item -LiteralPath "Env:$key" }
}
git -C $destination init --quiet
git -C $destination config --local core.hooksPath .githooks
