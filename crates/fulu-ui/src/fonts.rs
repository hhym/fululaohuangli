//! 中文字体：探测系统里可用的 CJK 字体并装进 egui。
//!
//! egui 自带字体不含中文，不装字体中文全是豆腐块。这里按候选列表逐个试，
//! 找到第一个能用就装上，并把「字体名 + 路径」回报给调用方（状态栏显示/debug 用）。
//!
//! ```no_run
//! fn boot(cc: &eframe::CreationContext<'_>) {
//!     if let Some(info) = fulu_ui::fonts::install_cjk(&cc.egui_ctx) {
//!         println!("已装中文字体：{info}");
//!     }
//! }
//! ```

use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui::{Context, FontData, FontDefinitions, FontFamily};

/// 各平台常见中文字体，按优先级排列（标题字体优先，正文其次）。
pub const CANDIDATES: &[&str] = &[
    // Windows
    r"C:\Windows\Fonts\msyh.ttc",      // 微软雅黑
    r"C:\Windows\Fonts\msyhbd.ttc",
    r"C:\Windows\Fonts\simhei.ttf",    // 黑体
    r"C:\Windows\Fonts\simsun.ttc",    // 宋体
    r"C:\Windows\Fonts\Deng.ttf",      // 等线
    r"C:\Windows\Fonts\SourceHanSansSC-Regular.otf",
    // Linux
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/opentype/noto/NotoSerifCJK-Regular.ttc",
    "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
    "/usr/share/fonts/truetype/arphic/uming.ttc",
    // Android（多数机型的文泉驿式思源/Noto CJK，路径各家略有不同）
    "/system/fonts/NotoSansCJK-Regular.ttc",
    "/system/fonts/NotoSansCJKsc-Regular.otf",
    "/system/fonts/NotoSansCJK-Regular.ttf",
    "/system/fonts/NotoSansSC-Regular.ttf",
    "/system/fonts/NotoSansHans-Regular.otf",
    "/system/fonts/DroidSansFallback.ttf",
    "/system/fonts/DroidSansFallbackFull.ttf",
    "/system/fonts/MiSans-Regular.ttf",
    // macOS
    "/System/Library/Fonts/PingFang.ttc",
    "/System/Library/Fonts/STHeiti Light.ttc",
    "/Library/Fonts/Arial Unicode.ttf",
];

/// 装好的字体信息。
pub struct FontInfo {
    pub name: String,
    pub path: PathBuf,
    pub bytes: usize,
}

impl std::fmt::Display for FontInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}（{} KB）", self.name, self.bytes / 1024)
    }
}

/// 在 `dir` 里找第一个 `.ttf/.ttc/.otf`，作为最后兜底。
fn scan_dir(dir: &str) -> Option<PathBuf> {
    let rd = std::fs::read_dir(dir).ok()?;
    let mut best: Option<(u8, PathBuf)> = None;
    for e in rd.flatten() {
        let p = e.path();
        let name = p.file_name()?.to_string_lossy().to_lowercase();
        if !(name.ends_with(".ttf") || name.ends_with(".ttc") || name.ends_with(".otf")) {
            continue;
        }
        // 名字里带这些的更可能是中文字体
        let score = if name.contains("yahei") || name.contains("cjk") || name.contains("han") {
            0
        } else if name.contains("hei") || name.contains("song") || name.contains("kai") {
            1
        } else {
            3
        };
        if best.as_ref().map(|(s, _)| score < *s).unwrap_or(true) {
            best = Some((score, p));
        }
    }
    best.map(|(_, p)| p)
}

fn pick() -> Option<PathBuf> {
    for c in CANDIDATES {
        let p = Path::new(c);
        if p.is_file() {
            // 太小的多半不是完整字体
            if std::fs::metadata(p).map(|m| m.len() > 200_000).unwrap_or(false) {
                return Some(p.to_path_buf());
            }
        }
    }
    for d in [
        r"C:\Windows\Fonts",
        "/usr/share/fonts/truetype",
        "/usr/share/fonts",
        "/System/Library/Fonts",
    ] {
        if let Some(p) = scan_dir(d) {
            return Some(p);
        }
    }
    None
}

/// 装中文字体；返回装上的那个，找不到返回 `None`（此时界面中文会显示方框）。
pub fn install_cjk(ctx: &Context) -> Option<FontInfo> {
    let path = pick()?;
    let bytes = std::fs::read(&path).ok()?;
    let name = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "cjk".to_string());

    let mut defs = FontDefinitions::default();
    defs.font_data
        .insert(name.clone(), Arc::new(FontData::from_owned(bytes.clone())));

    // 中文放末尾：拉丁字符仍用 egui 自带字体，中文回落到我们的字体
    for fam in [FontFamily::Proportional, FontFamily::Monospace] {
        defs.families.entry(fam).or_default().push(name.clone());
    }
    ctx.set_fonts(defs);

    Some(FontInfo { name, path, bytes: bytes.len() })
}

/// 把 UI 整体缩放一点，笔记本高分屏/4K 用。
pub fn set_zoom(ctx: &Context, scale: f32) {
    if (scale - 1.0).abs() > f32::EPSILON {
        ctx.set_zoom_factor(scale.clamp(0.6, 2.5));
    }
}
