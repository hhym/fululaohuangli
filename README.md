# 福禄老黄历 · fululaohuangli

用 Rust + egui 写的桌面万年历 / 老黄历，全部本地推算，不联网。

## 功能

- **年历**：一年 12 张月卡，显示农历月、月干支、当月两个节气，点卡片下钻到月历
- **月历**：7 列网格，公历日 + 农历日 / 节气 / 节日三色区分，左下角日干支，初一金点，今天高亮，点击进入日历
- **日历**：单日完整黄历 —— 公历 + 星期、农历、三柱干支（年/月/日，带第几甲子）、纳音、值神、建除、星宿、宜、忌、冲煞、财神/喜神/福神方位、彭祖百忌、节气节日
- **七日条**：日历视图下方给未来七天的农历、日干支、节日节气，以及当月节气一览
- **六十甲子**：干支与甲子序号互查（如「丙午（第 43 甲子）」）
- 窗口自适应：默认 760×680，最小 520×560，格子尺寸随宽度缩放

## 运行

```bash
cargo run --release
```

启动参数可直接指定视图：

```bash
fululaohuangli.exe -day     # 日历（默认）
fululaohuangli.exe -month   # 月历
fululaohuangli.exe -year    # 年历
```

产物：`target/release/fululaohuangli.exe`

## 依赖

- `eframe` / `egui` 0.38 —— 立即模式 GUI
- `chrono` —— 日期运算
- `lunar_rust` 1.0.1 —— 农历、节气、干支、宜忌、神煞（与 6tail lunar 同源）

## 说明

黄历数据全部由 `lunar_rust` 本地推算，不含任何网络请求。中文字体优先取系统 `msyh.ttc`（微软雅黑），缺失时依次回退 `msyhbd.ttc` / `simhei.ttf` / `simsun.ttc`。

## License

MIT © hhym
