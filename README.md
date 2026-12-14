# 福禄老黄历 · fululaohuangli

用 Rust + egui 写的桌面万年历 / 老黄历，纯本地计算，不联网、不联网查询黄历。

## 功能

- **时间显示（3 种结构 × 13 套发光配色）**：卡片式「本地时间」，右上角切结构、下方一排色点切配色，选择记在 `%APPDATA%\fululaohuangli\clock.txt`（如 `glow:5`）
  | 结构 | 长相 | CLI |
  | --- | --- | --- |
  | 数码管 | 七段圆角矩形手绘，不依赖字体 | `--clock=seg` |
  | 翻页 | 每位数字一张圆角卡，中间一道中缝，像翻页钟 | `--clock=flip` |
  | 发光 | 四层放大低透明叠出辉光 + 实色字芯，冒号用点缀色 | `--clock=glow` |

  发光配色共 13 套：前两套 `青霓` `琥珀` 是手调的，其余 11 套取自《表格_20261205》配色表——
  暖褐复古、墨绿黄铜、酒红米白、深紫霓虹、午夜青橙、电光玫红、雾蓝岩灰、鼠尾草绿、燕麦米杏、克莱因蓝、番茄红靛蓝。
  「主色」点数字，「背景」当屏幕，「点缀」点冒号和描边；浅底配色自动把字芯压深、深底配色往白里提亮。
  用法：`--clock=glow:3`（按序）、`--clock=深紫霓虹`（按名）、`--clock=cyan`（旧别名）

  卡片只放时钟，日期、农历、干支归日历页，页脚细条另带时辰干支与值神
- **主题**：6 套配色，右下角点选即时切换，选择记在 `%APPDATA%\fululaohuangli\theme.txt`，下次启动沿用
  | id | 名称 | 明暗 |
  | --- | --- | --- |
  | `yehangmolan` | 夜航墨蓝 | 深色（默认） |
  | `mojin` | 墨金 | 深色 |
  | `wuyezi` | 午夜紫 | 深色 |
  | `shimocheng` | 石墨橙 | 深色 |
  | `yunbailan` | 云白蓝 | 浅色 |
  | `songmolv` | 松墨绿 | 浅色 |
- **年历**：页眉「黄帝4723年 2026年 丙午年（马） 第43甲子」，黄帝纪元排最前；一年 12 张月卡，显示农历月、月干支、当月两个节气，点卡片下钻到月历
- **月历**：7 列网格，公历日 + 农历日 / 节气 / 节日三色区分，左下角显示日干支，初一有金点标记，今天高亮，点击进入日历；表头与日号按星期着色——**周一至周五绿、周六周日红**
- **日历（黄历页）**：单张黄历卡
  - 顶部日期胶囊（点一下回今天）、中央超大朱红日号、左右圆形翻页钮
  - 日号两侧竖排干支：左「丙午年 / 庚子月」，右「辛酉日 / 黄道吉日（黑道凶日）」
  - 彭祖百忌、宜 / 忌（淡底面板，长列表自动折行）、纳音·值神·建除·星宿、冲煞与财神/喜神/福神方位、节气节日
  - 底部横带：左侧「农历二零二六年十一月 + 初五日」，中间白底生肖章（当日所冲生肖 + 冲X），右侧星期；**横带底色按星期走，周六周日朱红、周一至周五松绿**
- **六十甲子**：干支与甲子序号互查（如「丙午（第 43 甲子）」）
- **抽签（62 栏 · 6283 支）**：年历 / 月历 / 日历 三视图左侧，签筒固定并排在右侧，不另起一块、不随视图切走
  - 7 个常用栏做快捷条（圣母 / 观音 / 关帝 / 天后 / 财神 / 黄大仙 / 月老），全部 62 栏走下拉，每栏标出签数
  - 点「诚心求签」随机摇一签：签号、吉凶、签头、四句签诗、分项（解曰 / 白话 / 财运 / 事业…），默认露前三项，可一键展开全部；签文区固定高度并带右侧滚动条，长签在卡内翻页
  - 圣母灵签（妙峰山·碧霞元君 100 签）数据取自 `hhym.github.io/bixia-yuanjun-lingqian`，排在签筒第一位
  - 签谱打包在 `assets/chouqian.tsv`（62 栏 6283 支，6.6 MB），编译进二进制，运行时零联网、零外部文件
  - `--qian=关帝` 启动即抽一签，`--chouqian-check` 打印各栏签数自检
- 窗口自适应：1240×980 默认，最小 1020×700（保证日历 + 签筒并排），格子尺寸随宽度缩放

## 截图

| 年历 | 月历 | 日历 |
| --- | --- | --- |
| 12 张月卡 | 网格 + 周末红 / 平日绿 | 黄历卡 + 宜忌 + 彩色横带 |

## 运行

```powershell
pwsh -File tools/vendor-patch.ps1   # 首次：拉取 lunar_rust 并打性能补丁到 vendor/
cargo run --release
```

带参数启动：

```powershell
.\target\release\fululaohuangli.exe --theme=mojin      # 指定主题（也可 --theme mojin）
.\target\release\fululaohuangli.exe --year             # 直接进年历；--month 进月历；--day 进日历（默认）
.\target\release\fululaohuangli.exe --segs             # 数码管自检：整条显示 0-9
.\target\release\fululaohuangli.exe --selfcheck        # 计时自检，结果写 selfcheck.txt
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