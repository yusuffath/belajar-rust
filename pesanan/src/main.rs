use chrono::Utc;
use pesanan::{Alamat, Pesanan, StatusPesanan};

fn main() {
    let p = Pesanan {
        nomor_resi: "MGT123".into(),
        berat_gram: Some(2300),
        tujuan: Alamat {
            nama_penerima: "Budi".into(),
            kota: "Surabaya".into(),
            kode_pos: "60111".into(),
        },
        status: StatusPesanan::Dibuat,
        dibuat_pada: Utc::now(),
        catatan: Some("Jangan dibanting".into()),
        tags: vec!["fragile".into()],
        metadata: Default::default(),
        ..Default::default()
    };

    println!("{}", serde_json::to_string_pretty(&p).unwrap());
    println!(
        "Dibuat (WIB): {}",
        p.dibuat_pada_wib().format("%A %d/%m/%Y %H:%M %Z")
    );

    let mut v = serde_json::to_value(&p).unwrap();
    if let Some(obj) = v.as_object_mut() {
        println!("=======");
        println!("{:?}", obj);
    }

    #[derive(serde::Serialize)]
    #[serde(default)]
    struct PesananPublik<'a> {
        data: &'a Pesanan,
        is_status: bool,
    }
    let pp = PesananPublik {
        data: &p,
        is_status: true,
    };
    let str_pp = serde_json::to_string_pretty(&pp).unwrap();
    println!("=======");
    println!("{}", str_pp);

    #[derive(serde::Serialize)]
    #[serde(default)]
    struct EmbedPesanan<'a, T> {
        #[serde(flatten)]
        data: &'a T,
        is_status: bool,
    }
    let ep = EmbedPesanan {
        data: &p,
        is_status: true,
    };
    let str_ep = serde_json::to_string_pretty(&ep).unwrap();
    println!("=======");
    println!("{}", str_ep);

    println!("{}", str_pp == str_ep);
}
