//! 墨水屏（e-ink）模式
//!
//! 墨水屏的约束和普通屏完全不同：颜色少（多数三色/十六灰阶）、刷新慢
//! （整屏刷新一次要几百毫秒，局部刷新还会留残影）、动画代价极高。
//! 所以这里不只是换配色，还要：
//!   · 白底黑字、纯色块，不用渐变 / 半透明叠色 / 柔光圆角
//!   · 时钟只显示到「分」，静帧不重绘（靠下一分钟对齐唤醒）
//!   · 秒表 / 配色点条关掉；摇签筒只给三张定格（左-右-左），不做连续摆动
//!
//! 打包时用 `tools/build-apk.sh --eink`（内部 `FLH_EINK=1`），
//! 运行期也能 `FLH_EINK=1` 打开，方便在桌面窗口里预览同样的排版。

use std::sync::OnceLock;

pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        // 编译期开关：构建脚本注入；桌面预览也可以靠环境变量临时打开
        option_env!("FLH_EINK").is_some() || std::env::var_os("FLH_EINK").is_some()
    })
}

/// 静态页的重绘间隔：一直等到下一个整分钟再多给 1 秒，保证「分」跳得准时
pub fn repaint_gap() -> std::time::Duration {
    use chrono::Timelike;
    let secs = chrono::Local::now().second() as u64;
    std::time::Duration::from_secs(61 - secs)
}
