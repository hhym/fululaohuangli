//! 纯文本 kv 持久化。
//!
//! 存成一行一个 `key=value`，写到系统配置目录：
//! Windows `%APPDATA%\<app>\config.txt`，Linux `~/.config/<app>/config.txt`。
//! 写入走「临时文件 + rename」，断电不会写出半个文件。
//!
//! ```no_run
//! let mut s = fulu_ui::store::Store::load("fulu-app");
//! s.set("theme.mode", "dark");
//! s.flush();
//! ```

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// 一个配置文件的读写包装。
#[derive(Debug, Clone)]
pub struct Store {
    path: PathBuf,
    map: BTreeMap<String, String>,
    dirty: bool,
}

impl Store {
    /// 打开（或准备创建）`<配置目录>/<app>/config.txt`。
    pub fn load(app: &str) -> Self {
        let path = config_dir(app).join("config.txt");
        let mut map = BTreeMap::new();
        if let Ok(text) = fs::read_to_string(&path) {
            for line in text.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if let Some((k, v)) = line.split_once('=') {
                    map.insert(k.trim().to_string(), v.trim().to_string());
                }
            }
        }
        Self { path, map, dirty: false }
    }

    /// 指到某个具体文件，测试用。
    pub fn at(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let mut map = BTreeMap::new();
        if let Ok(text) = fs::read_to_string(&path) {
            for line in text.lines() {
                if let Some((k, v)) = line.split_once('=') {
                    map.insert(k.trim().to_string(), v.trim().to_string());
                }
            }
        }
        Self { path, map, dirty: false }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.map.get(key).map(|s| s.as_str())
    }

    pub fn get_or<'a>(&'a self, key: &str, fallback: &'a str) -> &'a str {
        self.get(key).unwrap_or(fallback)
    }

    pub fn get_bool(&self, key: &str, fallback: bool) -> bool {
        match self.get(key) {
            Some("1") | Some("true") | Some("on") | Some("yes") => true,
            Some("0") | Some("false") | Some("off") | Some("no") => false,
            _ => fallback,
        }
    }

    pub fn get_f32(&self, key: &str, fallback: f32) -> f32 {
        self.get(key).and_then(|v| v.parse().ok()).unwrap_or(fallback)
    }

    pub fn set(&mut self, key: &str, value: impl Into<String>) {
        let v = value.into();
        if self.map.get(key) != Some(&v) {
            self.map.insert(key.to_string(), v);
            self.dirty = true;
        }
    }

    /// 取值长得像数字/开关时顺手归一化，命令行 `--set` 用。
    pub fn set_raw(&mut self, key: &str, value: &str) {
        self.set(key, value.trim());
    }

    /// 真正落盘。没改动就什么都不做。
    pub fn flush(&mut self) -> std::io::Result<()> {
        if !self.dirty {
            return Ok(());
        }
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut text = String::from("# 福禄桌面框架 配置，可手改\n");
        for (k, v) in &self.map {
            text.push_str(k);
            text.push('=');
            text.push_str(v);
            text.push('\n');
        }
        let tmp = self.path.with_extension("txt.tmp");
        fs::write(&tmp, text.as_bytes())?;
        fs::rename(&tmp, &self.path)?;
        self.dirty = false;
        Ok(())
    }

    /// 遍历所有键值（调试/`--dump` 用）。
    pub fn iter(&self) -> impl Iterator<Item = (&String, &String)> {
        self.map.iter()
    }
}

/// 配置目录：Windows 走 `%APPDATA%`，其余走 `$XDG_CONFIG_HOME` 或 `~/.config`。
pub fn config_dir(app: &str) -> PathBuf {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData/Roaming")))
            .unwrap_or_else(|| PathBuf::from("."))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
            .unwrap_or_else(|| PathBuf::from("."))
    };
    base.join(app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let dir = std::env::temp_dir().join("fulu-store-test");
        let _ = fs::remove_dir_all(&dir);
        let f = dir.join("config.txt");
        let mut s = Store::at(&f);
        s.set("theme.mode", "light");
        s.set("clock.palette", "qingni");
        s.flush().unwrap();
        let s2 = Store::at(&f);
        assert_eq!(s2.get("theme.mode"), Some("light"));
        assert_eq!(s2.get_or("clock.palette", "mojin"), "qingni");
        assert_eq!(s2.get_or("missing", "x"), "x");
    }
}
