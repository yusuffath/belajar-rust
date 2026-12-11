use chrono::{Datelike, Duration, NaiveDate, Weekday};

pub fn tambah_hari_kerja(mulai: NaiveDate, mut n: u32, libur: Option<&[NaiveDate]>) -> NaiveDate {
    let mut tgl = mulai;
    let weekend = |d: NaiveDate| matches!(d.weekday(), Weekday::Sat | Weekday::Sun);
    let holiday = |d: NaiveDate| libur.unwrap_or(&[]).contains(&d);

    while n > 0 {
        tgl += Duration::days(1);
        if !weekend(tgl) && !holiday(tgl) {
            n -= 1
        }
    }

    tgl
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tgl(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn jumat_tambah_1_jadi_senin() {
        assert_eq!(
            tambah_hari_kerja(tgl(2026, 12, 11), 1, None),
            tgl(2026, 12, 14)
        );
    }

    #[test]
    fn rabu_ke_jumat() {
        assert_eq!(
            tambah_hari_kerja(tgl(2026, 12, 09), 2, None),
            tgl(2026, 12, 11)
        );
    }

    #[test]
    fn seven_day_before_new_year_2026() {
        let tanggal = tgl(2026, 12, 24);
        let tambah_kerja = 3;
        let expected_last_day_work = tgl(2026, 12, 30);
        let hari_libur = [tgl(2026, 12, 25), tgl(2026, 12, 31)];

        assert_eq!(
            tambah_hari_kerja(tanggal, tambah_kerja, Some(&hari_libur)),
            expected_last_day_work
        )
    }
}
