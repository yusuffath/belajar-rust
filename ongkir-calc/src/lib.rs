pub fn hitung_ongkir(berat_gram: u32, tarif_per_kg: u64) -> u64 {
    let kg = berat_gram.div_ceil(1000).max(1) as u64;
    kg * tarif_per_kg
}

#[cfg(feature = "asuransi")]
pub fn biaya_asuransi(nilai_barang: u64) -> u64 {
    nilai_barang * 2 / 1000
}
