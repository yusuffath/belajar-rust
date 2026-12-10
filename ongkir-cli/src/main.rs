use ongkir_calc::{biaya_asuransi, hitung_ongkir};

fn main() {
    let ongkir = hitung_ongkir(2300, 9_000);
    let asuransi = biaya_asuransi(1_500_000);
    println!("Ongkir: Rp{ongkir}, Asuransi Rp{asuransi}")
}
