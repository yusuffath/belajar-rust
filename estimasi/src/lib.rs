use chrono::{Datelike, Duration, NaiveDate, Weekday};

pub fn tambah_hari_kerja(mulai: NaiveDate, mut n: u32) -> NaiveDate {
    let mut tgl = mulai;
    while n > 0 {
        tgl += Duration::days(1);
        if !matches!(tgl.weekday(), Weekday::Sat | Weekday::Sun) {
            n -= 1;
        }
    }

    tgl
}
