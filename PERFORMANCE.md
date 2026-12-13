# 性能：为什么原版会「卡」，怎么修的

## 现象

日历视图一打开就近乎冻结：切日期、拖动窗口都卡住好几秒，任务管理器里 CPU 只跑一个核。

## 定位

用逐字段计时（release）打点，单个日期把黄历字段算一遍：

| 字段 | 耗时 |
| --- | --- |
| `get_day_yi`（宜） | **1229 ms** |
| `get_day_ji`（忌） | **994 ms** |
| 纳音 / 值神 / 建除 / 星宿 / 冲煞 / 福神 / 彭祖 | 均 < 1 ms |

而界面每帧都要取这些东西（单日详情 + 七日条 7 天 + 当月 31 天节气），一帧就是十几秒。

## 根因

`lunar_rust 1.0.1` 的宜忌来自内置的一段 50 KB 压缩表 `COMPACTED`。问题有三层：

1. `static_funk!` 用 `Lazy` 缓存，但缓存的是 `DayYiJi::default()` —— 它的 `elems` 是 `None`。每次 `.clone()` 出来，`collect_yi_hexs()` 发现 `elems.is_none()` 就再 `setup()` 一遍，**等于每次调用都重新解析整张表**；
2. `setup()` 里定位分隔符的 `find_char_index_offset()` 每次调用都把整个 50 KB 字符串展开成 `Vec<char>`，并且逐字符拼 `String` 比较，整体近似 O(n²)；
3. 就算解析好，`DayYiJi` 也不是共享的，每次取数据都深拷贝整张表。

## 修法

`tools/vendor-patch.ps1` 把 crate 解到 `vendor/lunar_rust` 并打两处补丁，再在 `Cargo.toml` 末尾追加 `[patch.crates-io]` 指过去（重复执行幂等）：

1. 初始化时先 `setup()`：`static_funk!(__DAY_YI_JI, DayYiJi, DayYiJi::default().initialized())`，**只解析一次**；
2. `elems` 换成 `Arc<Vec<..>>`，`clone()` 只加引用计数，不再深拷贝。

这两处就足以消掉卡顿，首次解析仍是一次性的 1.3 s（已挪到后台线程，不挡首帧）。本机工作副本里还多做了一步：把 `setup()` 的定位逻辑换成单次字节扫描，首次解析进一步降到 0.35 s（脚本未包含，按需自行改）。

应用侧再补两刀：

- 宜忌大表放到启动后台线程预热，界面先显示「正在整理黄历数据…」，不阻塞首帧；
- 七日条与当月节气按「基准日 / 年月」缓存，不再每帧重算。

## 结果

| 指标 | 优化前 | 优化后 |
| --- | --- | --- |
| `get_day_yi` | 1229 ms | 0.25 ms |
| `get_day_ji` | 994 ms | 0.44 ms |
| 首次解析大表 | 1.3–2.2 s | 0.35 s（后台线程） |
| 日历视图一帧 | ≈ 15 s | < 2 ms |

## 复现

```powershell
pwsh -File tools/vendor-patch.ps1      # 拉 crate + 打补丁
cargo build --release
.\target\release\fululaohuangli.exe --selfcheck   # 结果写到 exe 同目录 selfcheck.txt
```

`--selfcheck` 会输出各字段耗时，另外附几个日期的干支与宜忌，方便和 lunar-python 等第三方实现对照。
