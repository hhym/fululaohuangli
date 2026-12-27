//! 历书附加盘：纳音、彭祖百忌、二十八宿、神煞方位、冲煞、甲子计数。
//!
//! 这些表都是「照书抄」的死表，公式部分（二十八宿轮值、甲子计数）用固定锚点推算，
//! 与港台通书口径一致；各家历书有出入的地方，界面上按「仅供参考」标注。

/// 纳音：六十甲子两两一组，共三十个。
const NAYIN: [&str; 30] = [
    "海中金", "炉中火", "大林木", "路旁土", "剑锋金", "山头火", "涧下水", "城头土", "白蜡金",
    "杨柳木", "泉中水", "屋上土", "霹雳火", "松柏木", "长流水", "砂中金", "山下火", "平地木",
    "壁上土", "金箔金", "覆灯火", "天河水", "大驿土", "钗钏金", "桑柘木", "大溪水", "沙中土",
    "天上火", "石榴木", "大海水",
];

/// 彭祖百忌 · 天干部分
const PENGZU_STEM: [&str; 10] = [
    "甲不开仓财物耗散",
    "乙不栽植千株不长",
    "丙不修灶必见灾殃",
    "丁不剃头头必生疮",
    "戊不受田田主不祥",
    "己不破券二比并亡",
    "庚不经络织机虚张",
    "辛不合酱主人不尝",
    "壬不汲水更难提防",
    "癸不词讼理弱敌强",
];

/// 彭祖百忌 · 地支部分
const PENGZU_BRANCH: [&str; 12] = [
    "子不问卜自惹祸殃",
    "丑不冠带主不还乡",
    "寅不祭祀神鬼不尝",
    "卯不穿井水泉不香",
    "辰不哭泣必主重丧",
    "巳不远行财物伏藏",
    "午不苫盖屋主更张",
    "未不服药毒气入肠",
    "申不安床鬼祟入房",
    "酉不会客醉坐颠狂",
    "戌不吃犬作怪上床",
    "亥不嫁娶不利新郎",
];

/// 二十八宿
pub const XINGXIU: [&str; 28] = [
    "角", "亢", "氐", "房", "心", "尾", "箕", "斗", "牛", "女", "虚", "危", "室", "壁", "奎",
    "娄", "胃", "昴", "毕", "觜", "参", "井", "鬼", "柳", "星", "张", "翼", "轸",
];

/// 二十八宿锚点：2026-12-26 为「胃」（与通书对表所得）
const XINGXIU_ANCHOR_YMD: (i32, u32, u32) = (2026, 12, 26);
const XINGXIU_ANCHOR_INDEX: usize = 16;

/// 财神方位（按日干）
const CAISHEN: [&str; 5] = ["东北", "西南", "正北", "正东", "正南"];
/// 喜神方位（按日干，甲己同）
const XISHEN: [&str; 5] = ["东北", "西北", "西南", "正南", "东南"];
/// 福神方位：走「甲己正北是福神，丙辛西北乾宫存，乙庚坤位戊癸艮，丁壬巽上妙追寻」这一派
/// （现代万年历通行的那一版，与 0.5.6 一致）
const FUSHEN: [&str; 5] = ["正北", "西南", "西北", "东南", "东北"];

/// 干支中文
pub const STEMS: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
pub const BRANCHES: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];
pub const ZODIAC: [&str; 12] = [
    "鼠", "牛", "虎", "兔", "龙", "蛇", "马", "羊", "猴", "鸡", "狗", "猪",
];

/// 纳音：`jiazi` 为 0..59 的六十甲子序号（甲子＝0）。
pub fn nayin(jiazi: usize) -> &'static str {
    NAYIN[(jiazi % 60) / 2]
}

/// 彭祖百忌两句：天干一句 + 地支一句。
pub fn pengzu(stem: usize, branch: usize) -> String {
    format!(
        "{}　{}",
        PENGZU_STEM[stem % 10],
        PENGZU_BRANCH[branch % 12]
    )
}

/// 二十八宿值日。`days` 为自公历元年起的儒略式天数差，这里直接用日期差算。
pub fn xingxiu(date: chrono::NaiveDate) -> &'static str {
    use chrono::NaiveDate;
    let anchor = NaiveDate::from_ymd_opt(XINGXIU_ANCHOR_YMD.0, XINGXIU_ANCHOR_YMD.1, XINGXIU_ANCHOR_YMD.2)
        .expect("锚点日期写错了");
    let diff = (date - anchor).num_days();
    let idx = (XINGXIU_ANCHOR_INDEX as i64 + diff).rem_euclid(28) as usize;
    XINGXIU[idx]
}

/// 甲子序号（0..59）：甲子＝0，按六十甲子表顺推。
pub fn jiazi(stem: usize, branch: usize) -> usize {
    let s = stem % 10;
    let b = branch % 12;
    // 甲子 0；同奇偶才合法，找 0..60 里第一个同时满足的
    for n in 0..60 {
        if n % 10 == s && n % 12 == b {
            return n;
        }
    }
    0
}

/// 财神方位（日干序号 0..9）
pub fn caishen(stem: usize) -> &'static str {
    CAISHEN[(stem % 10) / 2]
}

/// 喜神方位（甲己同方、乙庚同方……所以按 `stem % 5` 取）
pub fn xishen(stem: usize) -> &'static str {
    XISHEN[stem % 5]
}

/// 福神方位（甲己同方……按 `stem % 5` 取）
pub fn fushen(stem: usize) -> &'static str {
    FUSHEN[stem % 5]
}

/// 煞方（按日支）：申子辰煞南、寅午戌煞北、亥卯未煞西、巳酉丑煞东。
pub fn sha(branch: usize) -> &'static str {
    match branch % 12 {
        0 | 4 | 8 => "南",
        2 | 6 | 10 => "北",
        3 | 7 | 11 => "西",
        _ => "东",
    }
}

/// 冲：地支相冲（+6）、天干相冲（+4），合起来就是通书写的「冲(戊辰)」。
pub fn chong(stem: usize, branch: usize) -> (String, &'static str) {
    let s = (stem + 4) % 10;
    let b = (branch + 6) % 12;
    (format!("{}{}", STEMS[s], BRANCHES[b]), ZODIAC[b])
}

/// 年月各自的「第几甲子」：1984 年为第 1 甲子年，1984 年正月为该轮第 1 甲子月。
/// 月按公历月近似排（通书的月建以节气分月，界面上标的是「第 N 甲子」这种粗口径）。
pub fn jiazi_no_year(year: i32) -> i64 {
    ((year - 1984) as i64).rem_euclid(60) + 1
}

pub fn jiazi_no_month(year: i32, month: u32) -> i64 {
    (((year - 1984) as i64) * 12 + month as i64).rem_euclid(60) + 1
}

/// 农历年数字转汉字：二零二六
pub fn cn_year(year: i32) -> String {
    const D: [&str; 10] = ["零", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
    year.to_string()
        .chars()
        .map(|c| D[c.to_digit(10).unwrap_or(0) as usize])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn nayin_pairs() {
        assert_eq!(nayin(0), "海中金"); // 甲子乙丑
        assert_eq!(nayin(10), "山头火"); // 甲戌乙亥
        assert_eq!(nayin(59), "大海水"); // 壬戌癸亥
    }

    #[test]
    fn xingxiu_anchor_and_cycle() {
        assert_eq!(xingxiu(d(2026, 12, 26)), "胃");
        assert_eq!(xingxiu(d(2027, 1, 23)), "胃"); // 28 天后同一宿
        assert_eq!(xingxiu(d(2026, 12, 27)), "昴");
    }

    #[test]
    fn chong_and_sha_for_jiaxu() {
        // 甲戌日：冲戊辰（龙），煞北
        let (gz, animal) = chong(0, 10);
        assert_eq!(gz, "戊辰");
        assert_eq!(animal, "龙");
        assert_eq!(sha(10), "北");
    }

    #[test]
    fn jiazi_counters() {
        assert_eq!(jiazi(0, 0), 0);
        assert_eq!(jiazi(0, 10), 10); // 甲戌
        assert_eq!(jiazi_no_year(2026), 43);
        assert_eq!(jiazi_no_month(2026, 12), 37);
    }

    #[test]
    fn stem_directions() {
        assert_eq!(caishen(0), "东北"); // 甲乙
        assert_eq!(caishen(8), "正南"); // 壬癸
        assert_eq!(fushen(0), "正北"); // 甲己正北
        assert_eq!(xishen(0), "东北");
    }
}
