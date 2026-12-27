//! 墨水屏（e-ink）模式
//!
//! 墨水屏刷新慢、残影重、没有灰阶过渡。这里只做三件事：
//!   · 固定浅色纸面（打包时 `FLH_EINK=1` 注入，运行期也能用同名环境变量预览）
//!   · 时钟固定数码管、默认收起，只按整分重绘
//!   · 摇签/掷钱不做连续动画，点一下直接给结果
//!
//! 打包：`tools/build-apk.sh --eink`

/// 是不是墨水屏构建
pub fn on() -> bool {
    option_env!("FLH_EINK").is_some() || std::env::var_os("FLH_EINK").is_some()
}
