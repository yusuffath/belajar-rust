use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Alamat {
    pub nama_penerima: String,
    pub kota: String,
    pub kode_pos: String,
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StatusPesanan {
    #[default]
    Dibuat,
    Dijemput,
    DalamPerjalanan,
    Terkirim,
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct RiwayatStatus {
    pub status: StatusPesanan,
    pub waktu: DateTime<Utc>,
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Pesanan {
    #[serde(rename = "resi")]
    pub nomor_resi: String,
    pub berat_gram: Option<u32>,
    #[serde(default)]
    pub volume_gram: u32,
    pub tujuan: Alamat, // nested struct
    pub status: StatusPesanan,
    pub dibuat_pada: DateTime<Utc>, // → "2026-12-11T02:30:00Z"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catatan: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub metadata: HashMap<String, String>,
    #[serde(default)]
    pub riwayat: Vec<RiwayatStatus>,
}

#[cfg(test)]
mod tests {
    use std::{ops::Add, vec};

    use chrono::TimeDelta;
    use serde_json::Value;

    use super::*;

    const RAW_JSON: &str = r#"{
        "resi": "MGT123",
        "beratGram": 2300,
        "tujuan": { "namaPenerima": "Budi", "kota": "Surabaya", "kodePos": "60111" },
        "status": "DALAM_PERJALANAN",
        "dibuatPada": "2026-12-11T02:30:00Z"
    }
    "#;

    #[test]
    fn test_deserialize() {
        let p: Pesanan = serde_json::from_str(RAW_JSON).unwrap();
        assert_eq!(p.nomor_resi, "MGT123");
        assert_eq!(p.berat_gram.unwrap(), 2300);
        assert_eq!(
            p.tujuan,
            Alamat {
                nama_penerima: "Budi".to_string(),
                kota: "Surabaya".to_string(),
                kode_pos: "60111".to_string(),
            }
        );
        assert_eq!(p.status, StatusPesanan::DalamPerjalanan);

        let expected_created_on: DateTime<Utc> = "2026-12-11T02:30:00Z".parse().unwrap();

        assert_eq!(
            p.dibuat_pada
                .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            expected_created_on.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
        );
        assert_eq!(p.catatan, None);
        let empty_tags: Vec<String> = vec![];
        assert_eq!(p.tags, empty_tags);
        assert!(p.tags.is_empty());
        assert_eq!(p.metadata, HashMap::new());
    }

    #[test]
    fn roundtrip() {
        let p: Pesanan = serde_json::from_str(RAW_JSON).unwrap();
        let s = serde_json::to_string(&p).unwrap();
        assert!(!s.contains("catatan"));
        let back_p: Pesanan = serde_json::from_str(&s).unwrap();
        assert_eq!(p, back_p);
    }

    #[test]
    fn invalid_enum_variants_json() {
        let cp_raw = RAW_JSON;
        let invalid_raw_json = cp_raw.replace("DALAM_PERJALANAN", "dibuat");
        let p: Result<Pesanan, serde_json::Error> = serde_json::from_str(&invalid_raw_json);
        match p {
            Ok(_p) => {}
            Err(err) => {
                println!("{}", err.to_string());
                assert!(err.to_string().contains("unknown"));
            }
        }
        assert!(RAW_JSON != invalid_raw_json);
        assert!(RAW_JSON == cp_raw);
    }

    #[test]
    fn delete_grammation_field() {
        let p: Pesanan = serde_json::from_str(RAW_JSON).unwrap();
        let mut v = serde_json::to_value(&p).unwrap();
        if let Some(obj) = v.as_object_mut() {
            obj.remove("beratGram");
        }
        let res = serde_json::to_string_pretty(&v).unwrap();
        println!("{}", res);
        assert!(!res.contains("beratGram"));

        let new_p = Pesanan {
            nomor_resi: "1234".to_string(),
            tujuan: Alamat {
                nama_penerima: "yusuf".to_string(),
                kota: "suranaya".to_string(),
                kode_pos: "344543".to_string(),
            },
            ..Default::default()
        };
        let res2 = serde_json::to_string_pretty(&new_p).unwrap();
        println!("==========");
        println!("{}", res2);
        assert!(res2.contains("beratGram"));
    }

    #[test]
    fn volume_grammation_have_null_value_error() {
        let p: Pesanan = serde_json::from_str(RAW_JSON).unwrap();
        let mut v = serde_json::to_value(&p).unwrap();
        if let Some(obj) = v.as_object_mut() {
            obj.insert("volumeGram".into(), Value::Null);
        }
        let p2: Result<Pesanan, serde_json::Error> = serde_json::from_value(v);
        match p2 {
            Ok(_) => {}
            Err(err_str) => {
                assert!(err_str.to_string().len() != 0);
                assert!(err_str.to_string().contains("invalid type"));
            }
        }
    }

    #[test]
    fn initialize_new_field_riwayat_to_string_json() {
        let mut riwayat = Vec::<RiwayatStatus>::new();
        riwayat.push(RiwayatStatus {
            status: StatusPesanan::Dibuat,
            waktu: Utc::now().add(TimeDelta::hours(-4)),
        });
        riwayat.push(RiwayatStatus {
            status: StatusPesanan::Dijemput,
            waktu: Utc::now().add(TimeDelta::hours(-3)),
        });
        riwayat.push(RiwayatStatus {
            status: StatusPesanan::DalamPerjalanan,
            waktu: Utc::now().add(TimeDelta::hours(-2)),
        });
        riwayat.push(RiwayatStatus {
            status: StatusPesanan::Terkirim,
            waktu: Utc::now().add(TimeDelta::hours(-1)),
        });

        let p = Pesanan {
            nomor_resi: "WE-03044".to_string(),
            berat_gram: Some(23434),
            volume_gram: 23243,
            tujuan: Alamat {
                nama_penerima: "dodo".to_string(),
                kota: "kuba".to_string(),
                kode_pos: "243".to_string(),
            },
            status: StatusPesanan::DalamPerjalanan,
            dibuat_pada: Utc::now(),
            catatan: None,
            tags: vec!["1".to_string()],
            metadata: HashMap::from([
                ("sumber".to_string(), "mobile".to_string()),
                ("versi".to_string(), "2".to_string()),
            ]),
            riwayat: riwayat,
        };

        let res = serde_json::to_string_pretty(&p).unwrap();
        println!("{}", res)
    }
}
