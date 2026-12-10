#[derive(Debug, PartialEq)]
pub enum OngkirError {
    BeratNol,
    TarifNol,
}

pub fn hitung_ongkir(berat_gram: u32, tarif_per_kg: u64) -> u64 {
    let kg = berat_gram.div_ceil(1000).max(1) as u64;
    kg * tarif_per_kg
}

pub fn hitung_ongkir_checked(berat_gram: u32, tarif_per_kg: u64) -> Result<u64, OngkirError> {
    if berat_gram == 0 {
        return Err(OngkirError::BeratNol);
    }
    if tarif_per_kg == 0 {
        return Err(OngkirError::TarifNol);
    }

    Ok(hitung_ongkir(berat_gram, tarif_per_kg))
}

pub fn diskon(ongkir: u64, persen: u8) -> u64 {
    assert!(persen <= 100, "persen diskon maksimal 100, dapat {persen}");
    ongkir * (100 - persen as u64) / 100
}

fn bulatkan_ribuan(nilai: u64) -> u64 {
    nilai.div_ceil(1000) * 1000
}

pub fn total_bayar(ongkir: u64, biaya_admin: u64) -> u64 {
    bulatkan_ribuan(ongkir + biaya_admin)
}

#[cfg(feature = "asuransi")]
pub fn biaya_asuransi(nilai_barang: u64) -> u64 {
    nilai_barang * 2 / 1000
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn ongkir_dibulatkan_ke_atas_per_kg() {
        let cases = [
            (1, 9_000, 9_000),
            (1000, 9_000, 9_000),
            (1001, 9_000, 18_000),
            (2300, 9_000, 27_000),
        ];

        for (berat, tarif, expected) in cases {
            assert_eq!(
                hitung_ongkir(berat, tarif),
                expected,
                "berat={berat} tarif={tarif}"
            )
        }
    }

    #[test]
    fn berat_nol_error() {
        assert_eq!(hitung_ongkir_checked(0, 9_000), Err(OngkirError::BeratNol));
        assert!(hitung_ongkir_checked(1000, 0).is_err())
    }

    #[test]
    fn checked_pakai_operator_tanya() -> Result<(), OngkirError> {
        let ongkir = hitung_ongkir_checked(1500, 10_000)?;
        assert_eq!(ongkir, 20_000);
        Ok(())
    }

    #[test]
    #[should_panic(expected = "maksimal 100")]
    fn diskon_lebih_dari_100_panic() {
        diskon(10_000, 150);
    }

    #[test]
    fn fungsi_private_bisa_dites() {
        assert_eq!(bulatkan_ribuan(12_001), 13_000)
    }

    #[test]
    #[ignore = "lambat, jalankan dengan --ignored"]
    fn hitung_sejuta_kali() {
        for i in 1..=1_000_000u32 {
            assert!(hitung_ongkir(i, 1) >= 1)
        }
    }
}
