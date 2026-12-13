# 福禄老黄历 · fululaohuangli

用 Rust + egui 写的桌面万年历 / 老黄历，纯本地计算，不联网、不联网查询黄历。

## 功能

- **年历**：一年 12 张月卡，显示农历月、月干支、当月两个节气，点卡片下钻到月历
- **月历**：7 列网格，公历日 + 农历日 / 节气 / 节日三色区分，左下角显示日干支，初一有金点标记，今天高亮，点击进入日历
- **日历**：单日完整黄历 —— 公历 + 星期、农历、三柱干支（年/月/日，带第几甲子）、纳音、值神、建除、星宿、宜、忌、冲煞、财神/喜神/福神方位、彭祖百忌、节气节日
- **六十甲子**：干支与甲子序号互查（如「丙午（第 43 甲子）」）
- 窗口自适应：820×800 默认，最小 520×600，格子尺寸随宽度缩放

## 截图

| 年历 | 月历 | 日历 |
| --- | --- | --- |
| 12 张月卡 | 网格 + 节气高亮 | 宜忌冲煞全量 |

## 运行

```powershell
pwsh -File tools/vendor-patch.ps1   # 首次：拉取 lunar_rust 并打性能补丁到 vendor/
cargo run --release
```

产物：`target/release/fululaohuangli.exe`（release 约 6–8 MB）

跳过第一步也能编译（从 crates.io 取原版 `lunar_rust`），只是每次取宜忌都会慢 1 秒左右，详见 [PERFORMANCE.md](PERFORMANCE.md)。

脚本会把 crate 解到 `vendor/lunar_rust`，并在 `Cargo.toml` 末尾追加 `[patch.crates-io]` 指过去；重复执行是幂等的。

## 依赖

- `eframe` / `egui` 0.38 —— 立即模式 GUI
- `chrono` —— 日期运算
- `lunar_rust` 1.0.1 —— 农历、节气、干支、宜忌、神煞（与 6tail lunar 同源）；`vendor/lunar_rust` 是打过性能补丁的副本，用 `[patch.crates-io]` 接入

## 性能

原版 `lunar_rust` 取宜忌时每次都会重新解析内置的 50 KB 压缩表（定位函数先把整串展开成 `Vec<char>` 再逐位比较，近似 O(n²)），实测 `get_day_yi` 约 1.2 s、`get_day_ji` 约 1.0 s；界面每帧都要算，于是整页近乎冻结。

`tools/vendor-patch.ps1` 打的两处补丁（`vendor/lunar_rust`）：

1. 初始化时先 `setup()` —— 内置表只解析一次，之后复用；
2. `elems` 用 `Arc<Vec<..>>` 包裹 —— `clone()` 只加引用计数，不再深拷贝整张表。

应用侧再加一层：宜忌大表放启动后台线程预热（界面先显示「正在整理黄历数据…」），七日条与当月节气按日期/月份缓存，不再每帧重算。

| 指标 | 优化前 | 优化后 |
| --- | --- | --- |
| `get_day_yi` | 1229 ms | 0.25 ms |
| `get_day_ji` | 994 ms | 0.44 ms |
| 首次解析大表 | 1.3–2.2 s | 后台线程，不挡首帧 |
| 日历视图一帧 | ≈ 15 s | < 2 ms |

细节与复现方式见 [PERFORMANCE.md](PERFORMANCE.md)；`fululaohuangli.exe --selfcheck` 可自行计时。

## 说明

黄历数据全部由 `lunar_rust` 本地推算，不含任何网络请求。中文字体优先取系统 `msyh.ttc`（微软雅黑），缺失时依次回退 `msyhbd.ttc` / `simhei.ttf` / `simsun.ttc`。

## License

MIT
