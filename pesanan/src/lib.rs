use std::collections::HashMap;

use chrono::{DateTime, Utc};
use chrono_tz::{Asia::Jakarta, Tz};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Alamat {
    pub nama_penerima: String,
    pub kota: String,
    pub kode_pos: String,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "tipe", rename_all = "snake_case")]
pub enum Layanan {
    Reguler,
    Express { estimasi_jam: u8 },
    Cod { nilai: u64 },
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
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Pesanan {
    #[serde(rename = "resi")]
    pub nomor_resi: String,
    #[serde(skip_serializing_if = "Option::is_none")]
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

impl Pesanan {
    /// Field tetap disimpan sebagai UTC; konversi ke WIB hanya saat ditampilkan.
    pub fn dibuat_pada_wib(&self) -> DateTime<Tz> {
        self.dibuat_pada.with_timezone(&Jakarta)
    }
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
            Ok(p) => {
                assert_eq!(p.nomor_resi, "MGT123".to_string());
            }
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
        assert!(!res2.contains("beratGram"));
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
            riwayat,
        };

        let res = serde_json::to_string_pretty(&p).unwrap();
        println!("{}", res)
    }

    // ── Latihan 1: deny_unknown_fields ─────────────────────────────
    #[test]
    fn tolak_field_tidak_dikenal() {
        let mut v: Value = serde_json::from_str(RAW_JSON).unwrap();
        v.as_object_mut()
            .unwrap()
            .insert("kurir".into(), "JNE".into());

        let err = serde_json::from_value::<Pesanan>(v).unwrap_err();
        println!("{err}");
        assert!(err.to_string().contains("unknown field `kurir`"));
    }

    // ── Latihan 2: enum dengan data (internally tagged) ────────────
    #[test]
    fn layanan_serialize_jadi_json_bertag() {
        let semua = [
            Layanan::Reguler,
            Layanan::Express { estimasi_jam: 6 },
            Layanan::Cod { nilai: 150_000 },
        ];
        for l in &semua {
            println!("{}", serde_json::to_string(l).unwrap());
        }

        assert_eq!(
            serde_json::to_value(&semua[0]).unwrap(),
            serde_json::json!({ "tipe": "reguler" })
        );
        assert_eq!(
            serde_json::to_value(&semua[1]).unwrap(),
            serde_json::json!({ "tipe": "express", "estimasi_jam": 6 })
        );
        assert_eq!(
            serde_json::to_value(&semua[2]).unwrap(),
            serde_json::json!({ "tipe": "cod", "nilai": 150000 })
        );
    }

    #[test]
    fn layanan_deserialize_pilih_varian_dari_tag() {
        let l: Layanan = serde_json::from_str(r#"{"tipe":"cod","nilai":50000}"#).unwrap();
        assert_eq!(l, Layanan::Cod { nilai: 50_000 });

        // tag tidak dikenal → error
        let err = serde_json::from_str::<Layanan>(r#"{"tipe":"kilat"}"#).unwrap_err();
        assert!(err.to_string().contains("unknown variant `kilat`"));
    }

    // ── Latihan 3: tampilkan dibuat_pada dalam WIB ─────────────────
    #[test]
    fn dibuat_pada_tampil_dalam_wib() {
        let p: Pesanan = serde_json::from_str(RAW_JSON).unwrap(); // 02:30 UTC
        let wib = p.dibuat_pada_wib();
        assert_eq!(wib.format("%d/%m/%Y %H:%M %Z").to_string(), "11/12/2026 09:30 WIB");
        // momen yang sama, hanya beda tampilan
        assert_eq!(wib, p.dibuat_pada);
    }
}
