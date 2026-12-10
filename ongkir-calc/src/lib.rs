pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}

pub fn hitung_ongkir(berat_gram: u32, tarif_per_kg: u64) -> u64 {
    let kg = berat_gram.div_ceil(1000).max(1) as u64;
    kg * tarif_per_kg
}

#[cfg(feature = "asuransi")]
pub fn biaya_asuransi(nilai_barang: u64) -> u64 {
    nilai_barang * 2 / 1000
}
