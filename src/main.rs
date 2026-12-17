use sha2::{Sha256, Digest};

// 1. Herhangi bir metni SHA-256 ile hash'leyen yardımcı fonksiyon
fn hash_hesapla(veri: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(veri);
    hex::encode(hasher.finalize())
}

// 2. İki hash'i birleştirip tekrar hash'leyen fonksiyon
fn iki_hash_birlestir(sol: &str, sag: &str) -> String {
    let birlesmis = format!("{}{}", sol, sag);
    hash_hesapla(&birlesmis)
}

fn main() {
    // Örnek 4 veri (blockchain'deki transferler gibi düşün)
    let veriler = vec!["Ali -> Veli: 10", "Ayse -> Fatma: 25", "Can -> Cem: 5", "Ece -> Ege: 15"];

    // Her verinin hash'ini al (Yapraklar / Leaves)
    let mut yapraklar: Vec<String> = veriler.iter().map(|v| hash_hesapla(v)).collect();

    println!("--- Yaprak Hash'ler ---");
    for (i, h) in yapraklar.iter().enumerate() {
        println!("Yaprak {}: {}", i + 1, h);
    }

    // Merkle Root (Kök Hash) bulunana kadar ikişerli birleştir
    while yapraklar.len() > 1 {
        let mut yeni_seviye = Vec::new();

        for i in (0..yapraklar.len()).step_by(2) {
            let sol = &yapraklar[i];
            // Eğer tek sayıda eleman kaldıysa son elemanı kendisiyle eşleştir
            let sag = if i + 1 < yapraklar.len() {
                &yapraklar[i + 1]
            } else {
                &yapraklar[i]
            };

            let ust_hash = iki_hash_birlestir(sol, sag);
            yeni_seviye.push(ust_hash);
        }

        yapraklar = yeni_seviye;
    }

    println!("\n--- Merkle Root (Kök Hash) ---");
    println!("{}", yapraklar[0]);
}
#[allow(dead_code)]
fn merkle_root_hesapla(veriler: Vec<&str>) -> String {
    let mut yapraklar: Vec<String> = veriler.iter().map(|v| hash_hesapla(v)).collect();

    while yapraklar.len() > 1 {
        let mut yeni_seviye = Vec::new();
        for i in (0..yapraklar.len()).step_by(2) {
            let sol = &yapraklar[i];
            let sag = if i + 1 < yapraklar.len() {
                &yapraklar[i + 1]
            } else {
                &yapraklar[i]
            };
            yeni_seviye.push(iki_hash_birlestir(sol, sag));
        }
        yapraklar = yeni_seviye;
    }

    yapraklar[0].clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ayni_veriler_ayni_root_verir() {
        let v1 = vec!["Ali -> Veli: 10", "Ayse -> Fatma: 25"];
        let v2 = vec!["Ali -> Veli: 10", "Ayse -> Fatma: 25"];
        assert_eq!(merkle_root_hesapla(v1), merkle_root_hesapla(v2));
    }

    #[test]
    fn veri_degisirse_root_degisir() {
        let v1 = vec!["Ali -> Veli: 10", "Ayse -> Fatma: 25"];
        let v2 = vec!["Ali -> Veli: 11", "Ayse -> Fatma: 25"];
        assert_ne!(merkle_root_hesapla(v1), merkle_root_hesapla(v2));
    }
}