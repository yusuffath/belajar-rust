use ongkir_calc::{diskon, hitung_ongkir, total_bayar};

#[test]
fn alur_checkout() {
    let ongkir = hitung_ongkir(2300, 9_000);
    let setelah_diskon = diskon(ongkir, 10);
    assert_eq!(total_bayar(setelah_diskon, 1_500), 26_000);
}

#[cfg(feature = "asuransi")]
#[test]
fn asuransi_dua_permil() {
    assert_eq!(ongkir_calc::biaya_asuransi(1_500_000), 3_000);
}
