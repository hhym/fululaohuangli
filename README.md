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
- **秒表**：数码管左侧的小竖牌就是开关，点开读数变成 `MM:SS.CC`（超过一小时自动切成 `H:MM:SS`，此时不再显示百分秒）
  - 卡内左下是「开始 / 暂停 / 继续 / 清零」，右下角给出同精度的小字读数；运行中按 40 ms 重绘，百分秒是走动的
  - 三种时钟结构（数码管 / 翻页 / 发光）都支持小数点，秒表读数一样能切配色
  - 关掉开关会先结算读数，下次打开接着显示，不会丢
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
- **抽签（62 栏 · 6215 支）**：签筒并进日历卡——栏目下拉 + 抽签按钮塞在顶栏「今天」左边，签文在卡内右侧分栏显示，不再单独成卡
  - 顶栏「签筒 ▾」两字就是折叠开关：收起后签文区不画，日历占满整卡宽；再点「签筒 ▸」展开
  - 展开时签文区把卡片剩下的宽度和高度全铺满（日历固定 600px，签筒吃掉其余空间直到底部），底部不再放未来七日条与当月节气行
  - 7 个常用栏做快捷条（圣母 / 观音 / 关帝 / 天后 / 财神 / 黄大仙 / 月老），全部 61 栏走下拉，每栏标出签数
  - 点「诚心求签」随机摇一签：签号、吉凶、签头、四句签诗、分项（解曰 / 白话 / 财运 / 事业…），默认露前三项，可一键展开全部；签文区固定高度并带右侧滚动条，长签在卡内翻页
  - 圣母灵签（妙峰山·碧霞元君 100 签）数据取自 `hhym.github.io/bixia-yuanjun-lingqian`，排在签筒第一位
  - 签谱打包在 `assets/chouqian.tsv`（61 栏 6183 支，6.5 MB）+ `assets/lingke.tsv`（观音灵课 32 课），编译进二进制，运行时零联网、零外部文件
  - `--qian=关帝` 启动即抽一签，`--chouqian-check` 打印各栏签数自检
- 窗口自适应：1240×980 默认，最小 1020×700（保证日历 + 签文分栏），格子尺寸随宽度缩放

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

应用侧再加一层：宜忌大表放启动后台线程预热（界面先显示「正在整理黄历数据…」），七日条与当月节气的计算仍在 `extras` 模块里保留（当前界面不画）。

| 指标 | 优化前 | 优化后 |
| --- | --- | --- |
| `get_day_yi` | 1229 ms | 0.25 ms |
| `get_day_ji` | 994 ms | 0.44 ms |
| 首次解析大表 | 1.3–2.2 s | 后台线程，不挡首帧 |
| 日历视图一帧 | ≈ 15 s | < 2 ms |

细节与复现方式见 [PERFORMANCE.md](PERFORMANCE.md)；`fululaohuangli.exe --selfcheck` 可自行计时。

## 安卓版（`android` 分支）

`main` 分支只做桌面；安卓打包在 `android` 分支上维护，同一份 UI 代码跑在 NativeActivity 里。

- 入口拆分：应用本体在 `src/lib.rs`，桌面 `src/main.rs` 调 `run_desktop()`，安卓由 cargo-apk 的 NativeActivity 调 `android_main()`（`#[unsafe(no_mangle)]`）
- 字体：安卓没有 `msyh.ttc` 之类系统字体，随包编译进 1.2 MB 中文子集字体 `assets/fonts/NotoSansCJKsc-Subset.otf`（按 `src/*.rs` + `assets/chouqian.tsv` 里出现过的 5475 个字裁出来的），桌面端仍优先用系统字体
- 存档：`android_main` 先把 `HOME` 指到应用私有目录，主题 / 时钟配色的 txt 才会落盘
- 包名 `com.hhym.laohuangli`，minSdk 26 / targetSdk 34，一次出 **arm64-v8a + armeabi-v7a** 通用包（墨水屏设备 32 位也能装）
- 图标：`android/res/` 下的 mipmap（48/72/96/144/192 传统图标 + 108–432 的自适应前景，底色 `#F4CE72`），源图是 `assets/icon-disc.png`（圆形金色「曆」印）

```bash
# 依赖：rustup target add aarch64-linux-android armv7-linux-androideabi
#      cargo install cargo-apk、Android SDK + NDK 26
tools/build-apk.sh          # cargo apk build --lib --release + 图标回填 + 重签名
```

`cargo-apk` 不支持配图标，所以脚本分两步：先让它编 native 库、生成清单，再用 `aapt2 link` 把 `android/res` 里的图标打进包里、塞回 `.so`、`zipalign` 对齐后用 `apksigner` 重签（`extractNativeLibs="true"`）。

产物：`target/release/apk/fululaohuangli.apk`（约 12 MB，已签名）。

### 墨水屏版（`--eink`）

`tools/build-apk.sh --eink`（内部 `FLH_EINK=1`，`src/eink.rs`）编出的是同一套代码的墨水屏形态：label 变成「福禄老黄历·墨」，用 `android/res-eink/` 的黑白图标（金底红字「曆」灰度化、压成纯黑白），字体换成同字形的粗体子集 `assets/fonts/NotoSansCJKsc-Bold-Subset.otf`。桌面预览用 `FLH_EINK=1` 起同一个二进制即可。

墨水屏和普通屏的差别不只是配色，`src/eink.rs` 一处开关带动这些改动：

| 部位 | 墨水屏行为 | 原因 |
| --- | --- | --- |
| 主题 | 强制「水墨」单主题：纸白底 `#F7F6F2` + 近黑字，去掉 6 套主题和底部主题条 | 彩色在灰阶屏上糊成一片灰；黑白只有两种状态最干净 |
| 背景 / 卡片 | 纯色填充、实色描边、圆角 8，不用渐变和半透明叠色 | 渐变会出灰阶条纹，alpha 混出来对比度不够 |
| 时钟 | 固定数码管结构，只显示 `时:分`，隐藏秒表开关和 13 个配色点 | 百分秒/秒数每跳一下就要整屏重绘 |
| 重绘节奏 | 静帧不重绘，按 `61 - 当前秒` 对齐到下一个整分钟唤醒一次 | 墨水屏一次整屏刷新几百毫秒，还会留残影 |

窄屏（手机竖屏，逻辑宽 < 470）下换了另一套排法：

- 顶栏拆两排：上排「年历 / 月历 / 日历 + 今天 《 》」，下排左对齐「抽签 / 栏目下拉 / 签筒 展开」
- 数码时钟按可用宽度反算缩放（六位数字 + 两个冒号在 s=1 时共 359 点宽），不再有 0.72 的最小缩放下限，两侧不会被裁
- 黄历页：干支竖排改到日号下方一行横排，翻页圆钮贴到卡边；宜忌框减掉自身内边距，长列表正常折行；纳音/冲煞改成会换行的小字
- 年历改 3 列（4 列时「丙午年 庚子月」会串格）、月历 7 列放宽下限到 32 点、七日条只留阳历/农历/干支三行
- 主题胶囊从「右下角浮层」改成真正的底部固定栏，滚动区让出它的高度；安卓另加状态栏 30 点、手势条 16 点安全区
- 调试：`FLH_SIZE=360x800` 可指定窗口逻辑尺寸，配合 `xvfb-run` + `import` 就能在桌面复现手机布局
- 签筒：签筒模式下画一根竹筒插着一把签，静止微微呼吸；**不再支持摇一摇出签**（0.5.13 移除）
- **摇签筒（0.5.15）**：点「摇签」竹筒左右摇三下（约 1 秒；墨水屏退化成三张定格，每摆半秒），摇完签自落，不用再点
  - 一轮只出一签：签落之后按钮变灰「已出签」，提示「收起签筒再展开，可再摇一签」；重开签筒或换栏才解锁
  - 摇动时上一签会先收走，签条磕碰幅度随摆幅放大，筒底离地颠一下
  - 出签后签筒缩成一枚小筒，签文区尽量让高；解签可以**直接往下拖**（触摸拖拽 / 滚轮都行，签文里不再能选字，免得拖动变成选字）
- **观音灵课（0.5.14 新增）**：签筒里多出「观音灵课」一栏，三十二感应课（五钱掷卦），
  课名、卦象（○＝幕、金木水火土＝字）、卦辞、断曰、异文校记、出处齐全；
  数据在 `assets/lingke.tsv`，取自 [观音灵课三十二卦](https://hhym.github.io/guanyinlingqian/lingke.html)（灵岩山寺藏 1946 年手录本），简体照录
  - 曾经的做法：`src/motion.rs` 用 NDK 的 `ASensorManager_*` 直接读加速度计（不经 Java、不要权限），相邻采样做差判抖，摇起来整根快摆、停下自动出签
  - 移除原因：判据调到「≥6 次脉冲 + 280ms 持续抖动」仍会在轻碰时误触发，墨水屏上又只能靠静态跳帧，手感不可控；现在只保留「抽签」按钮，竹筒纯装饰

两点坑：

1. `--lib` 不能省——包里同时有 `bin`（桌面）和 `cdylib`（安卓），不加 cargo-apk 会在产物选择处 panic；
2. release 签名要 `CARGO_APK_RELEASE_KEYSTORE` + `CARGO_APK_RELEASE_KEYSTORE_PASSWORD` 两个环境变量（或 `[package.metadata.android.signing.release]`），否则报 `Configure a release keystore`。

## 说明

黄历数据全部由 `lunar_rust` 本地推算，不含任何网络请求。中文字体优先取系统 `msyh.ttc`（微软雅黑），缺失时依次回退 `msyhbd.ttc` / `simhei.ttf` / `simsun.ttc`。

## License

MIT