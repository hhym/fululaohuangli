<#
  拉取 crates.io 上的 lunar_rust 到 vendor/lunar_rust，打上性能补丁。

  用法（仓库根目录）：
      pwsh -File tools/vendor-patch.ps1

  打完补丁再 cargo build 就是快版本；不打也能编译，只是取宜忌会慢（见 PERFORMANCE.md）。
#>
param(
    [string]$Root = (Split-Path -Parent $PSScriptRoot),
    [string]$Version = "1.0.1"
)

$ErrorActionPreference = "Stop"

$vendorRoot = Join-Path $Root "vendor"
$target = Join-Path $vendorRoot "lunar_rust"

if (-not (Test-Path (Join-Path $target "Cargo.toml"))) {
    New-Item -ItemType Directory -Force -Path $vendorRoot | Out-Null
    $crate = Join-Path $vendorRoot "lunar_rust-$Version.crate"
    Write-Host "下载 lunar_rust $Version ..."
    Invoke-WebRequest "https://crates.io/api/v1/crates/lunar_rust/$Version/download" -OutFile $crate -UseBasicParsing
    tar -xzf $crate -C $vendorRoot
    Remove-Item $crate -Force
    if (Test-Path $target) { Remove-Item $target -Recurse -Force }
    Rename-Item (Join-Path $vendorRoot "lunar_rust-$Version") "lunar_rust"
}

function Patch-File {
    param([string]$File, [string[]]$Rules)

    $text = (Get-Content -LiteralPath $File -Raw) -replace "`r`n", "`n"
    $i = 0
    while ($i -lt $Rules.Count) {
        $from = $Rules[$i]
        $to = $Rules[$i + 1]
        $i += 2
        if ($text.Contains($to)) { continue }               # 已经打过
        if (-not $text.Contains($from)) { throw "补丁锚点未命中: $File" }
        $text = $text.Replace($from, $to)
    }
    Set-Content -LiteralPath $File -Value $text -NoNewline -Encoding utf8
    Write-Host (" patched " + (Split-Path -Leaf $File))
}

# 1) 表数据用 Arc 包裹，clone() 只加引用计数
Patch-File (Join-Path $target "src/lib/util/day_yi_ji.rs") @(
    "  elems: Option<Vec<DayYiJiElem>>,",
    "  // Arc 包裹：clone() 只加引用计数，避免每次取宜忌都深拷贝整张大表`n  elems: Option<std::sync::Arc<Vec<DayYiJiElem>>>,",
    "impl DayYiJi {`n  fn setup(&mut self) -> Self {",
    "impl DayYiJi {`n  /// 一次性解析内置大表，返回已就绪的实例（供 static_funk! 使用）`n  pub fn initialized(mut self) -> Self {`n    if self.elems.is_none() {`n      self.setup();`n    }`n    self`n  }`n`n  fn setup(&mut self) -> Self {",
    "    self.elems = Some(elems);",
    "    self.elems = Some(std::sync::Arc::new(elems));"
)

Patch-File (Join-Path $target "src/lib/util/time_yi_ji.rs") @(
    "  elems: Option<Vec<TimeYiJiElem>>,",
    "  // Arc 包裹：clone() 只加引用计数`n  elems: Option<std::sync::Arc<Vec<TimeYiJiElem>>>,",
    "impl TimeYiJi {`n  pub fn debug_print(&mut self) {",
    "impl TimeYiJi {`n  /// 一次性解析内置大表，返回已就绪的实例（供 static_funk! 使用）`n  pub fn initialized(mut self) -> Self {`n    if self.elems.is_none() {`n      self.setup();`n    }`n    self`n  }`n`n  pub fn debug_print(&mut self) {",
    "    self.elems = Some(elems);",
    "    self.elems = Some(std::sync::Arc::new(elems));"
)

# 2) static_funk! 初始化时先 setup()，只解析一次
Patch-File (Join-Path $target "src/lib/util/lunar_util.rs") @(
    "static_funk!(__DAY_YI_JI, DayYiJi, DayYiJi::default());",
    "static_funk!(__DAY_YI_JI, DayYiJi, DayYiJi::default().initialized());",
    "static_funk!(__TIME_YI_JI, TimeYiJi, TimeYiJi::default());",
    "static_funk!(__TIME_YI_JI, TimeYiJi, TimeYiJi::default().initialized());"
)

# 3) Cargo.toml 指向本地 vendor（没有才加）
$cargo = Join-Path $Root "Cargo.toml"
$cargoText = (Get-Content -LiteralPath $cargo -Raw) -replace "`r`n", "`n"
if (-not $cargoText.Contains("[patch.crates-io]")) {
    $cargoText = $cargoText.TrimEnd() + "`n`n[patch.crates-io]`nlunar_rust = { path = ""vendor/lunar_rust"" }`n"
    Set-Content -LiteralPath $cargo -Value $cargoText -NoNewline -Encoding utf8
    Write-Host " Cargo.toml 已加上 [patch.crates-io]"
}

Write-Host "完成，可以 cargo build --release 了。"
