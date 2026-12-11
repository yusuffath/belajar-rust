use chrono::{Datelike, Duration, NaiveDate, Weekday};

pub fn tambah_hari_kerja(mulai: NaiveDate, mut n: u32, libur: &[NaiveDate]) -> NaiveDate {
    let mut tgl = mulai;
    let weekend = |d: NaiveDate| matches!(d.weekday(), Weekday::Sat | Weekday::Sun);
    let holiday = |d: NaiveDate| libur.contains(&d);

    while n > 0 {
        tgl += Duration::days(1);
        if !weekend(tgl) && !holiday(tgl) {
            n -= 1;
        }
    }

    tgl
}

#[cfg(test)]
mod tests {

    use chrono::{DateTime, Utc};

    use super::*;

    fn tgl(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn jumat_tambah_1_jadi_senin() {
        assert_eq!(
            tambah_hari_kerja(tgl(2026, 12, 11), 1, &[]),
            tgl(2026, 12, 14)
        );
    }

    #[test]
    fn rabu_ke_jumat() {
        assert_eq!(
            tambah_hari_kerja(tgl(2026, 12, 9), 2, &[]),
            tgl(2026, 12, 11)
        );
    }

    #[test]
    fn seven_day_before_new_year_2026() {
        let tanggal = tgl(2026, 12, 24);
        let tambah_kerja = 3;
        let expected_last_day_work = tgl(2026, 12, 30);
        // let hari_libur = [tgl(2026, 12, 25), tgl(2026, 12, 31)];

        assert_eq!(
            tambah_hari_kerja(
                tanggal,
                tambah_kerja,
                // &hari_libur
                &[tgl(2026, 12, 25), tgl(2026, 12, 31)]
            ),
            expected_last_day_work
        )
    }

    #[test]
    fn when_adding_day_is_zero() {
        let tanggal = tgl(2026, 12, 24);
        let tambah_kerja = 0;
        let expected_last_day_work = tgl(2026, 12, 24);
        // let hari_libur = [tgl(2026, 12, 25), tgl(2026, 12, 31)];

        assert_eq!(
            tambah_hari_kerja(
                tanggal,
                tambah_kerja,
                // &hari_libur
                &[tgl(2026, 12, 25), tgl(2026, 12, 31)]
            ),
            expected_last_day_work
        )
    }

    #[test]
    #[should_panic]
    fn test_parsing_data_time() {
        let _: DateTime<Utc> = "2026-02-31 08:00:00+07:00".parse().unwrap();
        // println!("{}", raw_date);
        // let parsed_dat: DateTime<Utc> = raw_date.parse()?;
        // Ok(())
    }
}
