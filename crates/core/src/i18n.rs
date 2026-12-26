//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Lang { En, Pl, Zh }

static LANG: AtomicU8 = AtomicU8::new(0);
const EN: u8 = 0;
const PL: u8 = 1;
const ZH: u8 = 2;

pub fn set_lang(lang: Lang) {
    LANG.store(match lang { Lang::En => EN, Lang::Pl => PL, Lang::Zh => ZH }, Ordering::Relaxed);
}
pub fn lang() -> Lang {
    match LANG.load(Ordering::Relaxed) { EN => Lang::En, PL => Lang::Pl, _ => Lang::Zh }
}
pub fn polish() -> bool { lang() == Lang::Pl }
pub fn chinese() -> bool { lang() == Lang::Zh }

fn table(lang: Lang) -> &'static HashMap<&'static str, &'static str> {
    static TABLES: OnceLock<HashMap<Lang, HashMap<&'static str, &'static str>>> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut m = HashMap::new();
        m.insert(Lang::En, HashMap::new());
        m.insert(Lang::Pl, include_str!("pl.txt").lines().filter_map(|l| l.split_once(" = ")).collect());
        m.insert(Lang::Zh, include_str!("zh.txt").lines().filter_map(|l| l.split_once(" = ")).collect());
        m
    }).get(&lang).unwrap()
}

pub fn tr(en: &'static str) -> &'static str {
    let l = lang();
    if l == Lang::En { en } else { table(l).get(en).copied().unwrap_or(en) }
}
pub fn known(en: &str) -> bool {
    table(lang()).contains_key(en)
}

/// `n` of something, with Polish plural forms: `plural(5, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"])`.
/// Chinese has no plural distinction; the singular form is used for all counts.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3]) -> String {
    let word = match lang() {
        Lang::Pl => {
            match (n, n % 10, n % 100) {
                (1, ..) => pl[0],
                (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
                _ => pl[2],
            }
        }
        Lang::Zh => one,
        Lang::En => if n == 1 { one } else { many },
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const MONTHS_ZH: [&str; 12] = ["1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];
const DAYS_ZH: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
const SHORT_ZH: [&str; 7] = ["一", "二", "三", "四", "五", "六", "日"];

pub fn weekday(w: usize) -> &'static str {
    match lang() {
        Lang::Pl => DAYS_PL[w % 7],
        Lang::Zh => DAYS_ZH[w % 7],
        Lang::En => DAYS[w % 7],
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    match lang() {
        Lang::Pl => SHORT_PL[w % 7],
        Lang::Zh => SHORT_ZH[w % 7],
        Lang::En => &DAYS[w % 7][..3],
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    match lang() {
        Lang::Pl => MONTHS_PL_NOM[i],
        Lang::Zh => MONTHS_ZH[i],
        Lang::En => MONTHS[i],
    }
}
/// Polish names of days are written small, but not at the beginning of a line.
/// Chinese has no capitalisation.
pub fn capital(s: &str) -> String {
    if chinese() {
        s.to_string()
    } else {
        let mut c = s.chars();
        c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
    }
}
/// `Thursday, December 24` / `czwartek, 24 grudnia` / `12月24日 周四`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    match lang() {
        Lang::Pl => format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i]),
        Lang::Zh => format!("{}月{}日 {}", d.m, d.d, weekday(d.weekday())),
        Lang::En => format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let f = |n| plural(n, "file", "files", p);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set_lang(Lang::Pl);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set_lang(Lang::Zh);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "12月24日 周四");
        assert_eq!(weekday(0), "周一");
        assert_eq!(month(1), "1月");
        assert_eq!(plural(1, "file", "files", p), "1 file");
        assert_eq!(plural(5, "file", "files", p), "5 file");
        set_lang(Lang::En);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }
}
