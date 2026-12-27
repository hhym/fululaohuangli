//! 主题：深浅模式 × 配色板 → 一套实际绘制用的颜色与字号。

use egui::{Color32, Vec2};

use crate::palette::{self, Palette};
use crate::store::Store;
use crate::util;

/// 深浅模式。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Dark,
    Light,
}

impl Mode {
    pub fn id(self) -> &'static str {
        match self {
            Mode::Dark => "dark",
            Mode::Light => "light",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Mode::Dark => "深色",
            Mode::Light => "浅色",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "dark" | "深色" | "暗" => Some(Mode::Dark),
            "light" | "浅色" | "亮" => Some(Mode::Light),
            _ => None,
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            Mode::Dark => Mode::Light,
            Mode::Light => Mode::Dark,
        }
    }
}

/// 由「配色板 + 模式」推导出的绘制用主题。
#[derive(Clone, Debug)]
pub struct Theme {
    pub mode: Mode,
    pub pal: &'static Palette,
    /// 窗口底
    pub bg: Color32,
    /// 卡片面
    pub card: Color32,
    /// 卡片内的次级面（淡底）
    pub panel: Color32,
    /// 主文字
    pub text: Color32,
    /// 次级文字
    pub text_dim: Color32,
    /// 更弱的提示文字
    pub text_weak: Color32,
    /// 主色 / 点缀色（已按可读性校正）
    pub primary: Color32,
    pub accent: Color32,
    /// 描边
    pub line: Color32,
    /// 强调块（选中态胶囊）
    pub chip_on: Color32,
    /// 圆角
    pub radius: f32,
    /// 字号：标题 / 小标题 / 正文 / 说明 / 巨号
    pub fs_title: f32,
    pub fs_head: f32,
    pub fs_body: f32,
    pub fs_small: f32,
    pub fs_mega: f32,
}

impl Theme {
    pub fn of(pal: &'static Palette, mode: Mode) -> Self {
        let dark = mode == Mode::Dark;
        // 浅色模式不要拿底色直接提亮（会把饱和底色洗成灰扑扑的脏纸），
        // 统一往白里掺，得到带一点配色倾向的纸面。
        let bg = if dark { util::darken(pal.bg, 0.35) } else { util::mix(pal.bg, Color32::WHITE, 0.93) };
        let card = if dark { util::lighten(pal.bg, 0.05) } else { util::mix(pal.bg, Color32::WHITE, 0.985) };
        let panel = if dark { util::lighten(pal.bg, 0.10) } else { util::mix(pal.bg, Color32::WHITE, 0.955) };

        let text = if dark { util::lighten(pal.primary, 0.80) } else { util::darken(pal.bg, 0.75) };
        let text = util::readable(text, card);
        let text_dim = if dark { util::lighten(pal.primary, 0.35) } else { util::darken(pal.primary, 0.10) };
        // 弱提示色不能直接拿底色提亮——底色与卡片底几乎同色时会糊成一片，
        // 统一以次级文字色为基准往卡片底方向退 30%。
        let text_weak = util::mix(text_dim, card, 0.30);

        // 主色/点缀色必须在卡片底上读得出来：浅色底上压深、深色底上提亮，
        // 都交给 readable()，否则像克莱因蓝这种本身就很深的配色，
        // 深色模式下会变成「深蓝字压深蓝底」。
        let lift = |c: Color32| util::readable(c, card);

        Self {
            mode,
            pal,
            bg,
            card,
            panel,
            text,
            text_dim,
            text_weak,
            primary: lift(pal.primary),
            accent: lift(pal.accent),
            line: if dark { util::alpha(util::lighten(card, 0.6), 24) } else { util::alpha(util::darken(card, 0.5), 28) },
            chip_on: if dark { util::alpha(pal.primary, 46) } else { util::alpha(pal.primary, 34) },
            radius: 14.0,
            fs_title: 26.0,
            fs_head: 17.0,
            fs_body: 14.5,
            fs_small: 12.0,
            fs_mega: 58.0,
        }
    }

    /// 主色带透明度的底色，卡片里做淡底块用。
    pub fn tint(&self, a: u8) -> Color32 {
        util::alpha(self.primary, a)
    }

    /// 主色/点缀色配出来的渐淡描边。
    pub fn glow_line(&self) -> Color32 {
        util::alpha(self.accent, 60)
    }

    pub fn gap(&self, v: f32) -> Vec2 {
        Vec2::new(0.0, v)
    }
}

/// 主题状态：当前配色 + 模式，负责读写配置。
#[derive(Clone, Debug)]
pub struct ThemeState {
    pub index: usize,
    pub mode: Mode,
}

impl Default for ThemeState {
    fn default() -> Self {
        Self { index: palette::DEFAULT, mode: Mode::Dark }
    }
}

impl ThemeState {
    pub fn new(index: usize, mode: Mode) -> Self {
        Self { index, mode }
    }

    pub fn theme(&self) -> Theme {
        Theme::of(palette::get(self.index), self.mode)
    }

    pub fn palette(&self) -> &'static Palette {
        palette::get(self.index)
    }

    /// 配置键：`theme.palette` / `theme.mode`
    pub fn load(store: &Store) -> Self {
        let index = store
            .get("theme.palette")
            .and_then(palette::index_of)
            .unwrap_or(palette::DEFAULT);
        let mode = store
            .get("theme.mode")
            .and_then(Mode::parse)
            .unwrap_or(Mode::Dark);
        Self { index, mode }
    }

    pub fn save(&self, store: &mut Store) {
        store.set("theme.palette", self.palette().id);
        store.set("theme.mode", self.mode.id());
    }

    /// 标题右侧显示的文字：`深色 · 墨金`
    pub fn title(&self) -> String {
        format!("{} · {}", self.mode.label(), self.palette().name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn themes_are_readable() {
        for p in palette::PALETTES {
            for m in [Mode::Dark, Mode::Light] {
                let t = Theme::of(p, m);
                let d = (util::luminance(t.text) - util::luminance(t.card)).abs();
                assert!(d > 0.3, "{} {:?} 对比不足 {d}", p.id, m);
            }
        }
    }
}
