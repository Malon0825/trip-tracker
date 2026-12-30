//! Local calendar helpers. Days run from 4:00 to 4:00 local time.
pub const DAY: i64 = 86_400;
pub const START: i64 = 4 * 3600;
pub const WEEKDAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

pub fn civil(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m as u32, (doy - (153 * mp + 2) / 5 + 1) as u32)
}
pub fn days_from(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (m as i64 + 9) % 12;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + (153 * mp + 2) / 5 + d as i64 - 1 - 719_468
}
pub fn date_str(n: i64) -> String {
    let (y, m, d) = civil(n);
    format!("{y:04}-{m:02}-{d:02}")
}
pub fn parse(s: &str) -> Option<i64> {
    let mut i = s.split('-');
    let (y, m, d) = (i.next()?.parse().ok()?, i.next()?.parse().ok()?, i.next()?.parse().ok()?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) { return None; }
    let n = days_from(y, m, d);
    (date_str(n) == s).then_some(n)
}
/// Diary date for a moment. `tz` is minutes ahead of UTC.
pub fn day_of(t: i64, tz: i32) -> i64 { (t + tz as i64 * 60 - START).div_euclid(DAY) }
pub fn day_start(n: i64, tz: i32) -> i64 { n * DAY + START - tz as i64 * 60 }
/// 0 is Monday.
pub fn weekday(n: i64) -> usize { (n + 3).rem_euclid(7) as usize }
/// Minutes after local midnight.
pub fn minute(t: i64, tz: i32) -> i64 { (t + tz as i64 * 60).rem_euclid(DAY) / 60 }
pub fn hm(t: i64, tz: i32) -> String { let m = minute(t, tz); format!("{:02}:{:02}", m / 60, m % 60) }
pub fn clock(min: i64) -> String { let h = min / 60 % 12; format!("{}:{:02}", if h == 0 { 12 } else { h }, min % 60) }
