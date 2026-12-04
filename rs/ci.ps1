# AccelWorld RS 本地 CI 四关卡（PL011.03 落位；GitHub Actions 于 PL011.14 接线复用同一命令集）
# 用法：在任意目录执行 `pwsh rs/ci.ps1`；任一关卡失败立即退出非零
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = "Stop"
Set-Location "$PSScriptRoot"

Write-Host "== 关卡 1/4 fmt（格式检查）=="
cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) { Write-Host "FAIL: fmt"; exit 1 }

Write-Host "== 关卡 2/4 clippy（警告即红）=="
cargo clippy --locked --workspace --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { Write-Host "FAIL: clippy"; exit 1 }

Write-Host "== 关卡 3/4 test（全量单测）=="
cargo test --locked --workspace
if ($LASTEXITCODE -ne 0) { Write-Host "FAIL: test"; exit 1 }

Write-Host "== 关卡 4/4 core 依赖树零 egui/eframe（单向分层机器强制）=="
$tree = cargo tree --locked -p accel-core --edges normal --format "{p}"
# FIX006.18：关卡 4 同样校验退出码——原实现命令失败时 $tree 为空 → -match 假 → 静默通过
if ($LASTEXITCODE -ne 0) { Write-Host "FAIL: cargo tree 执行失败"; exit 1 }
if ($tree -match "egui|eframe") {
    Write-Host "FAIL: accel-core 依赖树混入 egui/eframe"
    exit 1
}

Write-Host "ALL_GREEN: 四关卡全过"

# ===== rs/ci.ps1 说明区 =====
# 关卡 4 原理：cargo tree 展平 core 正式依赖（--edges normal 排除 dev），
#   包名逐行匹配 egui/eframe——core 是纯业务 crate，任何 GUI 依赖混入即架构违规
# FIX006.18：四关卡一律先判 $LASTEXITCODE（原关卡 4 漏判，命令失败会静默通过）
# GitHub Actions（PL011.14/FIX017.19）直接调用本脚本——四关卡唯一实现，不复制门禁逻辑
# fmt 用 --check：本地格式化须主动 cargo fmt 提交，CI 只做守门
