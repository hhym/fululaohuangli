//! 农历 + 老黄历（lunar_rust，与 Go 版 6tail/lunar-go 同源）

use chrono::{Datelike, Local, NaiveDate};
use lunar_rust::lunar::LunarRefHelper;
use lunar_rust::solar::{self, SolarRefHelper};

#[derive(Clone, Default, Debug)]
#[allow(dead_code)]
pub struct Lunar {
    pub date: String,
    pub month_day: String,
    pub week: String,
    pub lunar: String,
    pub ganzhi: String,
    pub tag: String,
    /// 黄帝纪年（农历年 + 2697）
    pub huangdi: String,
    /* ---- 老黄历 ---- */
    /// 日干支，如「辛酉」
    pub day_gz: String,
    /// 宜
    pub yi: String,
    /// 忌
    pub ji: String,
    /// 冲煞，如「冲(乙卯)兔煞东」
    pub chong: String,
    /// 值神，如「明堂（吉）」
    pub zhishen: String,
    /// 财神 / 喜神 / 福神方位
    pub positions: String,
    /// 彭祖百忌
    pub pengzu: String,
}

pub fn today() -> Lunar {
    of(Local::now().date_naive())
}

pub fn of(date: NaiveDate) -> Lunar {
    const WEEK: [&str; 7] = [
        "星期日",
        "星期一",
        "星期二",
        "星期三",
        "星期四",
        "星期五",
        "星期六",
    ];
    let solar = solar::from_ymd(date.year() as i64, date.month() as i64, date.day() as i64);
    let lunar = solar.get_lunar();

    let mut tag = lunar.get_festivals().into_iter().next().unwrap_or_default();
    if tag.is_empty() {
        tag = lunar.get_jie_qi();
    }

    Lunar {
        date: date.format("%Y-%m-%d").to_string(),
        month_day: format!("{}月{}日", date.month(), date.day()),
        week: WEEK[date.weekday().num_days_from_sunday() as usize].to_string(),
        lunar: format!(
            "{}月{}",
            lunar.get_month_in_chinese(),
            lunar.get_day_in_chinese()
        ),
        ganzhi: format!(
            "{}年 {}年",
            lunar.get_year_in_gan_zhi(),
            lunar.get_year_sheng_xiao()
        ),
        tag,
        huangdi: format!("黄帝{}年", lunar.get_year() + 2697),
        day_gz: lunar.get_day_in_gan_zhi(),
        yi: lunar.get_day_yi(None).join(" "),
        ji: lunar.get_day_ji(None).join(" "),
        chong: format!("冲{}煞{}", lunar.get_day_chong_desc(), lunar.get_day_sha()),
        zhishen: format!(
            "{}（{}）",
            lunar.get_day_tian_shen(),
            lunar.get_day_tian_shen_luck()
        ),
        positions: format!(
            "财神{}　喜神{}　福神{}",
            lunar.get_day_position_cai_desc(),
            lunar.get_day_position_xi_desc(),
            lunar.get_day_position_fu_desc(None)
        ),
        pengzu: format!("{}　{}", lunar.get_peng_zu_gan(), lunar.get_peng_zu_zhi()),
    }
}
