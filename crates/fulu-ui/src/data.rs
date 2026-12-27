//! 内嵌数据表：把 `assets/*.tsv` 用 `include_str!` 编进二进制，运行时零外部文件。
//!
//! 文件格式很简单：首行可选 `#` 注释，之后每行一条记录，用 `\t` 分隔字段；
//! 以 `#` 开头的行都当注释跳过。字段里不能有换行。
//!
//! ```
//! const TEXT: &str = "#id\t名称\n1\t甲\n2\t乙";
//! let t = fulu_ui::data::Table::parse(TEXT);
//! for rec in t.records() { println!("{}", rec[1]); }
//! ```

/// 解析后的表：保留字段，按列名取值。
#[derive(Debug, Clone, Default)]
pub struct Table {
    /// 列名（首行 `#` 注释里若有 `列名1\t列名2` 就取这个）
    pub header: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    /// 默认按 `\t` 分隔。
    pub fn parse(text: &str) -> Self {
        Self::parse_with(text, '\t')
    }

    /// 自定义分隔符解析。
    pub fn parse_with(text: &str, sep: char) -> Self {
        let mut header = Vec::new();
        let mut rows = Vec::new();
        for (i, line) in text.lines().enumerate() {
            let line = line.trim_end_matches('\r');
            if line.is_empty() {
                continue;
            }
            if let Some(h) = line.strip_prefix("#") {
                // 首行注释若带分隔符，视作列名
                if i == 0 && h.contains(sep) {
                    header = h.split(sep).map(|s| s.trim().to_string()).collect();
                }
                continue;
            }
            rows.push(line.split(sep).map(|s| s.to_string()).collect());
        }
        Self { header, rows }
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn records(&self) -> impl Iterator<Item = &[String]> {
        self.rows.iter().map(|r| r.as_slice())
    }

    pub fn row(&self, i: usize) -> Option<&[String]> {
        self.rows.get(i).map(|r| r.as_slice())
    }

    /// 按列名取某一行的字段。
    pub fn cell(&self, row: usize, col: &str) -> Option<&str> {
        let idx = self.header.iter().position(|h| h == col)?;
        self.rows.get(row)?.get(idx).map(|s| s.as_str())
    }

    /// 按列名筛出所有匹配的行下标。
    pub fn find(&self, col: &str, value: &str) -> Vec<usize> {
        let Some(idx) = self.header.iter().position(|h| h == col) else {
            return Vec::new();
        };
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.get(idx).map(|v| v == value).unwrap_or(false))
            .map(|(i, _)| i)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "#id\t名称\t数目\n1\t甲\t10\n2\t乙\t20\n";

    #[test]
    fn parse_and_query() {
        let t = Table::parse(SAMPLE);
        assert_eq!(t.header, ["id", "名称", "数目"]);
        assert_eq!(t.len(), 2);
        assert_eq!(t.cell(1, "名称"), Some("乙"));
        assert_eq!(t.find("名称", "甲"), vec![0]);
    }
}
