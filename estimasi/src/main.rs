use estimasi::tambah_hari_kerja;

use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Timelike, Utc};
use chrono_tz::{
    Asia::{Jakarta, Jayapura, Makassar},
    Tz,
};

fn time_now_utc() -> DateTime<Utc> {
    Utc::now()
}

fn time_now_local() -> DateTime<Local> {
    Local::now()
}

fn time_now_wib() -> DateTime<Tz> {
    Utc::now().with_timezone(&Jakarta)
}

fn main() {
    let tgl = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();
    let jam = NaiveTime::from_hms_opt(16, 30, 0).unwrap();
    let pickup = tgl.and_time(jam);

    let pickup_wib = Jakarta.from_local_datetime(&pickup).unwrap();
    println!("Pickup  : {}", pickup_wib.format("%A %d/%m/%Y %H:%M %Z"));

    let cutoff = NaiveTime::from_hms_opt(15, 0, 0).unwrap();
    let sla = if pickup.time() > cutoff { 3 } else { 2 };
    let estimasi = tambah_hari_kerja(tgl, sla, &[]);
    println!("Estimasi: {}", estimasi.format("%A %d/%m/%Y"));

    let utc = pickup_wib.with_timezone(&Utc);
    println!("UTC     : {}", utc.to_rfc3339());
    println!(
        "WIB     : {}",
        utc.with_timezone(&Jakarta).format("%H:%M %Z")
    );
    println!(
        "WITA    : {}",
        utc.with_timezone(&Makassar).format("%H:%M %Z")
    );
    println!(
        "WIT     : {}",
        utc.with_timezone(&Jayapura).format("%H:%M %Z")
    );

    let p = NaiveDateTime::parse_from_str("25/12/2026 08:00", "%d/%m/%Y %H:%M");

    let selisih = match p {
        Ok(p) => p - pickup,
        Err(err) => {
            eprintln!("gagal parse tanggal: {err}");
            return;
        }
    };
    println!(
        "Selisih : {} hari {} jam",
        selisih.num_days(),
        selisih.num_hours() % 24
    );

    let tm_utc = time_now_utc();
    println!(
        "WIB     : {}",
        tm_utc.with_timezone(&Jakarta).format("%H:%M %Z")
    );

    let now = time_now_local();
    let now_wib = time_now_wib();
    assert_eq!(
        now.format("%d/%m/%Y").to_string(),
        now_wib.format("%d/%m/%Y").to_string()
    );

    let hour_local = now.hour();
    let hour_utc = tm_utc.with_timezone(&Local).hour();
    println!("{} {}", hour_local, hour_utc);

    println!(
        "Local {} (offset {}) | WIB {}",
        now.format("%H:%M"),
        now.offset(),
        now_wib.format("%H:%M %Z")
    );
}
