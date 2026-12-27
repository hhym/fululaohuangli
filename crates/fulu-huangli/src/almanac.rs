//! 老黄历数据层：公历 ↔ 农历、干支、节气、建除十二神、黄黑道、时辰吉凶。
//!
//! 农历与节气换算交给 `lunar-lite`（天文后端，1900–2150 与港台历书一致）；
//! 建除十二神、十二值神、时辰吉凶这些是**规则推演**，各家历书取舍不同，
//! 界面上要标「仅供参考」，不要当成唯一标准。

use chrono::{Datelike, Duration, Local, NaiveDate, Timelike, Weekday};
use crate::panchang;
use lunar_lite::{
    current_solar_term, four_pillars_from_solar_date, solar_to_lunar, SolarDate, StemBranch,
};

/// 宜忌：按下值「建除十二神」给一组常用的宜/忌，顺序即建、除、满……闭。
const JIANCHU_YIJI: [(&str, &[&str], &[&str]); 12] = [
    (
        "建",
        &["祭祀", "祈福", "出行", "上任", "会亲友", "立券", "交易", "纳财", "开市", "上梁"],
        &["安葬", "破土", "掘井", "开仓", "动土"],
    ),
    (
        "除",
        &["祭祀", "祈福", "解除", "疗病", "扫舍", "沐浴", "拆卸", "出行"],
        &["嫁娶", "赴任", "求财", "开市", "入宅"],
    ),
    (
        "满",
        &["祭祀", "祈福", "结网", "开市", "交易", "立券", "纳财", "栽种", "牧养"],
        &["服药", "求医", "安葬", "赴任", "上任"],
    ),
    (
        "平",
        &["修饰垣墙", "平治道涂", "嫁娶", "修造", "涂泥", "栽种"],
        &["开渠", "掘井", "词讼", "出行", "入宅"],
    ),
    (
        "定",
        &["祭祀", "祈福", "冠笄", "嫁娶", "修造", "交易", "立券", "纳财", "入学"],
        &["词讼", "出行", "移徙", "开仓"],
    ),
    (
        "执",
        &["祭祀", "祈福", "捕捉", "纳畜", "筑堤", "嫁娶", "收养"],
        &["开市", "求财", "移徙", "出财", "出行"],
    ),
    (
        "破",
        &["破屋坏垣", "求医治病", "拆卸"],
        &["嫁娶", "开市", "动土", "出行", "入宅", "安葬"],
    ),
    (
        "危",
        &["祭祀", "祈福", "安床", "修造", "拆卸", "伐木"],
        &["登高", "出行", "嫁娶", "移徙"],
    ),
    (
        "成",
        &[
            "祭祀", "祈福", "开市", "交易", "立券", "纳财", "嫁娶", "入宅", "移徙",
            "入学", "动土", "上梁",
        ],
        &["词讼", "破土", "安葬"],
    ),
    (
        "收",
        &["祭祀", "纳财", "收账", "进人口", "纳畜", "捕捉"],
        &["出行", "开仓", "安葬", "嫁娶"],
    ),
    (
        "开",
        &[
            "祭祀", "祈福", "求嗣", "开光", "解除", "理发", "会亲友", "栽种", "开市",
            "动土", "上梁", "入学",
        ],
        &["嫁娶", "入宅", "移徙", "出火", "安葬", "开仓", "出货财"],
    ),
    (
        "闭",
        &["祭祀", "祈福", "筑堤", "塞穴", "补垣", "安葬"],
        &["开市", "出行", "嫁娶", "开仓", "求医"],
    ),
];

/// 十二值神（黄道六、黑道六），子日起青龙，依次轮值。
const ZHISHEN: [(&str, bool); 12] = [
    ("青龙", true),
    ("明堂", true),
    ("天刑", false),
    ("朱雀", false),
    ("金匮", true),
    ("天德", true),
    ("白虎", false),
    ("玉堂", true),
    ("天牢", false),
    ("玄武", false),
    ("司命", true),
    ("勾陈", false),
];

const BRANCHES: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];
/// 时辰起点，子时 23:00–01:00
const HOUR_SPAN: [&str; 12] = [
    "23–01", "01–03", "03–05", "05–07", "07–09", "09–11", "11–13", "13–15", "15–17", "17–19",
    "19–21", "21–23",
];
const ZODIAC: [&str; 12] = [
    "鼠", "牛", "虎", "兔", "龙", "蛇", "马", "羊", "猴", "鸡", "狗", "猪",
];

/// 时辰吉凶档位
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Luck {
    Ji,
    Ping,
    Xiong,
}

impl Luck {
    pub fn label(self) -> &'static str {
        match self {
            Luck::Ji => "吉",
            Luck::Ping => "平",
            Luck::Xiong => "凶",
        }
    }
}

pub struct HourLuck {
    pub name: String,
    pub span: &'static str,
    pub level: Luck,
}

#[allow(dead_code)]
pub struct AlmanacDay {
    pub date: NaiveDate,
    pub weekday: String,
    /// 「周六」这种短写法，红条上用
    pub weekday_short: String,
    pub solar_full: String,
    /// 大字用的日
    pub big_day: String,
    pub month_line: String,
    pub lunar_text: String,
    pub ganzhi_text: String,
    pub zodiac: String,
    pub term_text: String,
    /// 下一个节气：「小寒 · 1月5日 · 还有 14 天」
    pub next_term: String,
    pub huangdi: String,
    pub jianchu: &'static str,
    pub zhishen: &'static str,
    pub huangdao: bool,
    pub yi: &'static [&'static str],
    pub ji: &'static [&'static str],
    pub hours: Vec<HourLuck>,
    pub moon: &'static str,
    pub day_branch: &'static str,
    pub month_branch: &'static str,

    // ── 盘面用的补料（纳音、彭祖、神煞这些按表推）
    pub day_ganzhi: String,
    pub day_stem: usize,
    pub day_branch_idx: usize,
    pub year_ganzhi: String,
    pub month_ganzhi: String,
    pub lunar_year_text: String,
    pub lunar_month_text: String,
    pub lunar_month_short: String,
    pub lunar_day_text: String,
    pub lunar_short: String,
    pub pengzu: String,
    pub nayin: &'static str,
    pub xingxiu: &'static str,
    pub chong_sha: String,
    /// 冲的那一个生肖（甲戌日冲戊辰，辰＝龙）
    pub chong_zodiac: &'static str,
    pub shensha: String,
    pub jiazi_year: i64,
    pub jiazi_month: i64,
    pub term_today: Option<&'static str>,
    /// 当前钟点所在时辰：「申时 壬申」
    pub hour_text: String,
    /// 当前时辰吉凶
    pub hour_luck: Luck,
    /// 本月节气：「12月7日 大雪 · 12月22日 冬至」
    pub month_terms: String,
}

/// 日格/七日条这种只要一点信息的轻量结构
#[derive(Clone, Debug)]
pub struct DayBrief {
    pub date: NaiveDate,
    pub day: u32,
    pub month: u32,
    /// 冬月十八
    pub lunar: String,
    /// 甲戌
    pub ganzhi: String,
    pub term: Option<&'static str>,
}

fn weekday_short(d: Weekday) -> &'static str {
    match d {
        Weekday::Mon => "周一",
        Weekday::Tue => "周二",
        Weekday::Wed => "周三",
        Weekday::Thu => "周四",
        Weekday::Fri => "周五",
        Weekday::Sat => "周六",
        Weekday::Sun => "周日",
    }
}

/// 农历月的口语名：十一月叫冬月，十二月叫腊月
fn month_short(name: &str) -> String {
    match name {
        "十一月" => "冬月".to_string(),
        "十二月" => "腊月".to_string(),
        other => other.to_string(),
    }
}

fn weekday_cn(d: Weekday) -> &'static str {
    match d {
        Weekday::Mon => "星期一",
        Weekday::Tue => "星期二",
        Weekday::Wed => "星期三",
        Weekday::Thu => "星期四",
        Weekday::Fri => "星期五",
        Weekday::Sat => "星期六",
        Weekday::Sun => "星期日",
    }
}

fn as_solar(d: NaiveDate) -> SolarDate {
    SolarDate {
        year: d.year(),
        month: d.month() as u8,
        day: d.day() as u8,
    }
}

fn gan(sb: StemBranch) -> String {
    format!("{}{}", sb.stem().chinese_name(), sb.branch().chinese_name())
}

/// 六合：子丑、寅亥、卯戌、辰酉、巳申、午未
fn liu_he(a: usize, b: usize) -> bool {
    matches!(
        (a.min(b), a.max(b)),
        (0, 1) | (2, 11) | (3, 10) | (4, 9) | (5, 8) | (6, 7)
    )
}

/// 三合：申子辰、亥卯未、寅午戌、巳酉丑
fn san_he(a: usize, b: usize) -> bool {
    const GROUPS: [[usize; 3]; 4] = [[8, 0, 4], [11, 3, 7], [2, 6, 10], [5, 9, 1]];
    GROUPS.iter().any(|g| g.contains(&a) && g.contains(&b))
}

fn moon_phase(lunar_day: u8) -> &'static str {
    match lunar_day {
        1 => "朔月（新月）",
        2..=6 => "蛾眉月",
        7..=9 => "上弦月",
        10..=14 => "盈凸月",
        15..=16 => "望月（满月）",
        17..=21 => "亏凸月",
        22..=23 => "下弦月",
        24..=29 => "残月",
        _ => "晦月",
    }
}


/// 某年某月有多少天
pub fn days_in_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    let first_next = NaiveDate::from_ymd_opt(ny, nm, 1);
    let first = NaiveDate::from_ymd_opt(year, month, 1);
    match (first, first_next) {
        (Some(a), Some(b)) => (b - a).num_days() as u32,
        _ => 30,
    }
}

/// 当前钟点落在第几个时辰（子时为 0）
pub fn hour_index(hour: u32) -> usize {
    (((hour + 1) / 2) % 12) as usize
}

/// 某个公历月里的节气：[(日, 节气名)]
pub fn terms_in_month(year: i32, month: u32) -> Vec<(u32, &'static str)> {
    let mut out = Vec::new();
    let mut d = NaiveDate::from_ymd_opt(year, month, 1);
    while let Some(day) = d {
        if day.month() != month {
            break;
        }
        if let Ok(Some(t)) = lunar_lite::solar_term_on(as_solar(day)) {
            out.push((day.day(), t.chinese_name()));
        }
        d = day.succ_opt();
    }
    out
}

/// 日格和七日条只需要的少量字段
pub fn brief(date: NaiveDate) -> DayBrief {
    let solar = as_solar(date);
    let lunar = solar_to_lunar(solar).ok();
    let pillars = four_pillars_from_solar_date(solar, 6).ok();
    let term = lunar_lite::solar_term_on(solar).ok().flatten();
    let lunar_full = lunar
        .map(|l| format!("{}{}", month_short(l.chinese_month_name()), l.chinese_day_name()))
        .unwrap_or_else(|| "—".to_string());
    DayBrief {
        date,
        day: date.day(),
        month: date.month(),
        lunar: lunar_full,
        ganzhi: pillars.map(|p| gan(p.daily)).unwrap_or_else(|| "—".to_string()),
        term: term.map(|t| t.chinese_name()),
    }
}

/// 算某一天的老黄历；越界或历法异常时退化成只显示公历。
pub fn for_date(date: NaiveDate) -> AlmanacDay {
    let solar = as_solar(date);
    let lunar = solar_to_lunar(solar).ok();
    let now_idx = hour_index(Local::now().hour());
    let pillars = four_pillars_from_solar_date(solar, now_idx as u8).ok();

    let day_stem = pillars.map(|p| p.daily.stem().index()).unwrap_or(0);
    let day_branch_idx = pillars.map(|p| p.daily.branch().index()).unwrap_or(0);
    let month_branch_idx = pillars.map(|p| p.monthly.branch().index()).unwrap_or(0);

    let jianchu_idx = (day_branch_idx + 12 - month_branch_idx) % 12;
    let (jianchu, yi, ji) = JIANCHU_YIJI[jianchu_idx];
    // 黄黑道十二神：按月支起青龙（子月申日起青龙），再由日支顺推
    let qinglong_start = (month_branch_idx * 2 + 8) % 12;
    let zhishen_idx = (day_branch_idx + 12 - qinglong_start) % 12;
    let (zhishen, huangdao) = ZHISHEN[zhishen_idx];

    // 时辰吉凶：与日支六合/三合为吉，相冲为凶，其余为平
    let hours: Vec<HourLuck> = (0..12)
        .map(|i| {
            let level = if (i + 12 - day_branch_idx) % 12 == 6 {
                Luck::Xiong
            } else if liu_he(i, day_branch_idx) || san_he(i, day_branch_idx) {
                Luck::Ji
            } else {
                Luck::Ping
            };
            HourLuck {
                name: format!("{}时", BRANCHES[i]),
                span: HOUR_SPAN[i],
                level,
            }
        })
        .collect();

    let (term_text, term_start) = match current_solar_term(solar) {
        Ok((term, start)) => {
            let start_date = NaiveDate::from_ymd_opt(
                start.date.year,
                start.date.month as u32,
                start.date.day as u32,
            );
            let nth = start_date
                .map(|s| (date - s).num_days() + 1)
                .unwrap_or(1)
                .max(1);
            (format!("{} 第 {} 天", term.chinese_name(), nth), start_date)
        }
        Err(_) => ("—".to_string(), None),
    };
    let _ = term_start;

    let next_term = {
        let mut found = String::from("—");
        for i in 1..=30 {
            let d = date + Duration::days(i);
            if let Ok(Some(t)) = lunar_lite::solar_term_on(as_solar(d)) {
                found = format!(
                    "{} · {}月{}日 · 还有 {} 天",
                    t.chinese_name(),
                    d.month(),
                    d.day(),
                    i
                );
                break;
            }
        }
        found
    };

    let term_today = lunar_lite::solar_term_on(solar).ok().flatten().map(|t| t.chinese_name());

    let month_terms = {
        let items: Vec<String> = terms_in_month(date.year(), date.month())
            .into_iter()
            .map(|(d, name)| format!("{}月{}日 {}", date.month(), d, name))
            .collect();
        items.join(" · ")
    };

    let lunar_month_text = lunar
        .map(|l| l.chinese_month_name().to_string())
        .unwrap_or_else(|| "—".to_string());
    let lunar_month_short = month_short(&lunar_month_text);
    let lunar_day = lunar
        .map(|l| l.chinese_day_name().to_string())
        .unwrap_or_else(|| "—".to_string());

    let (chong_gz, chong_animal) = panchang::chong(day_stem, day_branch_idx);
    let hour_now = hours.get(now_idx).map(|h| h.level).unwrap_or(Luck::Ping);
    let hour_ganzhi = pillars
        .map(|p| format!("{}时 {}", BRANCHES[now_idx], gan(p.hourly)))
        .unwrap_or_else(|| format!("{}时", BRANCHES[now_idx]));

    AlmanacDay {
        date,
        weekday: weekday_cn(date.weekday()).to_string(),
        weekday_short: weekday_short(date.weekday()).to_string(),
        solar_full: format!("{}年{}月{}日", date.year(), date.month(), date.day()),
        big_day: format!("{:02}", date.day()),
        month_line: format!("{}月 · {}", date.month(), date.year()),
        lunar_text: lunar
            .map(|l| format!("{}{}", l.chinese_month_name(), l.chinese_day_name()))
            .unwrap_or_else(|| "—".to_string()),
        ganzhi_text: pillars
            .map(|p| {
                format!(
                    "{}年 {}月 {}日",
                    gan(p.yearly),
                    gan(p.monthly),
                    gan(p.daily)
                )
            })
            .unwrap_or_else(|| "—".to_string()),
        zodiac: pillars
            .map(|p| ZODIAC[p.yearly.branch().index()].to_string())
            .unwrap_or_else(|| "—".to_string()),
        term_text,
        next_term,
        huangdi: format!("黄帝{}年", date.year() + 2697),
        jianchu,
        zhishen,
        huangdao,
        yi,
        ji,
        hours,
        moon: lunar.map(|l| moon_phase(l.day)).unwrap_or("—"),
        day_branch: BRANCHES[day_branch_idx],
        month_branch: BRANCHES[month_branch_idx],

        day_ganzhi: format!("{}{}", panchang::STEMS[day_stem], BRANCHES[day_branch_idx]),
        day_stem,
        day_branch_idx,
        year_ganzhi: pillars.map(|p| gan(p.yearly)).unwrap_or_else(|| "—".to_string()),
        month_ganzhi: pillars.map(|p| gan(p.monthly)).unwrap_or_else(|| "—".to_string()),
        lunar_year_text: lunar
            .map(|l| panchang::cn_year(l.year))
            .unwrap_or_else(|| "—".to_string()),
        lunar_month_text,
        lunar_month_short: lunar_month_short.clone(),
        lunar_day_text: format!("{}日", lunar_day),
        lunar_short: format!("{}{}", lunar_month_short, lunar_day),
        pengzu: panchang::pengzu(day_stem, day_branch_idx),
        nayin: panchang::nayin(panchang::jiazi(day_stem, day_branch_idx)),
        xingxiu: panchang::xingxiu(date),
        chong_sha: format!("冲({}){}煞{}", chong_gz, chong_animal, panchang::sha(day_branch_idx)),
        chong_zodiac: chong_animal,
        shensha: format!(
            "财神{} · 喜神{} · 福神{}",
            panchang::caishen(day_stem),
            panchang::xishen(day_stem),
            panchang::fushen(day_stem)
        ),
        jiazi_year: panchang::jiazi_no_year(date.year()),
        jiazi_month: panchang::jiazi_no_month(date.year(), date.month()),
        term_today,
        hour_text: hour_ganzhi,
        hour_luck: hour_now,
        month_terms,
    }
}

/// 今天
pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

/// 相对今天偏移若干天
pub fn shifted(days: i64) -> NaiveDate {
    today() + Duration::days(days)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn lunar_new_year_is_first_day() {
        // 2026 年春节是 2 月 17 日，正月初一
        let a = for_date(d(2026, 2, 17));
        assert_eq!(a.lunar_text, "正月初一");
        assert_eq!(a.zodiac, "马");
    }

    #[test]
    fn winter_solstice_is_a_solar_term() {
        let a = for_date(d(2026, 12, 22));
        assert!(a.term_text.starts_with("冬至"), "{}", a.term_text);
    }

    #[test]
    fn jianchu_walks_twelve() {
        // 挑一段不跨节气（月建不变）的十二天，建除十二神应该各出现一次。
        // 3 月 5 日惊蛰、3 月 20 日春分，3/6–3/17 整段月支不动。
        let mut seen = std::collections::HashSet::new();
        for i in 0..12 {
            seen.insert(for_date(shifted_from(d(2026, 3, 6), i)).jianchu);
        }
        assert_eq!(seen.len(), 12);
    }

    fn shifted_from(base: NaiveDate, i: i64) -> NaiveDate {
        base + Duration::days(i)
    }

    #[test]
    fn hours_have_one_chong() {
        let a = for_date(d(2026, 12, 22));
        let xiong = a.hours.iter().filter(|h| h.level == Luck::Xiong).count();
        assert_eq!(xiong, 1);
    }
}
