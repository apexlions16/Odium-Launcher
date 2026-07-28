# ADR 0001: Tauri ve Rust güvenlik sınırı

Durum: Kabul edildi  
Tarih: 2026-07-28

## Karar

Tauri 2, React arayüzünü dar ve tipli Rust komutlarına bağlar. Dosya sistemi,
ağ paketi, imza, oyun algılama ve kurulum işlemleri Rust tarafında kalır.

## Gerekçe

Tauri'nin capability modeli frontend yetkilerini sınırlandırır; Rust ise yol ve
dosya işlemlerinde tek politika noktası sağlar. Electron tabanlı bir Node
yardımcı süreci bu ürün için gereksiz geniş saldırı yüzeyi oluştururdu.

