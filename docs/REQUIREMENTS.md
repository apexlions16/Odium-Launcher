# Gereksinim Sınıflandırması

Bu belge, ürün promptundaki gereksinimleri izlenebilir bir teslim sözleşmesine
dönüştürür. Faz numaraları `ROADMAP.md` ile aynıdır.

## İşlevsel gereksinimler

| Kimlik | Gereksinim | Faz | Faz 1 durumu |
| --- | --- | --- | --- |
| F-01 | Ana sayfa, kütüphane, keşfet, indirme, haber, topluluk, destek ve ayarlar akışları | 1 | Tamamlandı |
| F-02 | Steam, Epic ve GOG oyun algılama | 3 | Arayüz örneği |
| F-03 | Şemalı ve imzalı proje manifesti | 4 | Şema ve Rust ayrıştırıcı hazır |
| F-04 | Devam edebilir indirme kuyruğu | 5 | Arayüz örneği |
| F-05 | Staging, yedek, atomik kurulum ve rollback | 6 | Bilinçli olarak kapalı |
| F-06 | Doğrulama, onarım ve güvenli kaldırma | 7 | Bilinçli olarak kapalı |
| F-07 | İmzalı launcher güncellemesi ve rollback | 8 | Planlandı |
| F-08 | Paket üretme ve imzalama CLI'ı | 9 | Dizin ayrıldı |

## Güvenlik gereksinimleri

| Kimlik | Gereksinim | Güven sınırı |
| --- | --- | --- |
| S-01 | Frontend keyfî dosya sistemi veya shell erişimi alamaz | Tauri capabilities + Rust IPC |
| S-02 | Dış URL yalnızca `https` ve izinli host ile açılır | `odium-security` içindeki Rust politikası |
| S-03 | Manifest şeması, imzası ve paket hash'i yazma öncesi doğrulanır | Rust doğrulama kapısı |
| S-04 | Arşiv çıkarma boyut, dosya sayısı ve hedef yol ile sınırlandırılır | Manifest sözleşmesi + installer |
| S-05 | Oyun dışı ve kapsam dışı yollar reddedilir | Normalize edilmiş izinli kökler |
| S-06 | Loglarda kullanıcı ve makineye özgü yollar maskelenir | Faz 2 log katmanı |

## Deneyim ve erişilebilirlik

| Kimlik | Gereksinim | Faz 1 kanıtı |
| --- | --- | --- |
| U-01 | Windows odaklı, koyu ve Odium marka diliyle tutarlı arayüz | Token sistemi ve resmî marka varlıkları |
| U-02 | Minimum 1024×640, hedef 1366×768 ve üzeri | `TESTING.md` görünüm matrisi |
| U-03 | Klavye odağı, anlamlı etiketler ve azaltılmış hareket | Focus stilleri, ARIA ve media query |
| U-04 | Türkçe öncelikli, İngilizceye hazır kaynak yapısı | `LOCALIZATION.md` |
| U-05 | Hata, boş, yükleniyor ve işlem durumu yüzeyleri | Ortak UI bileşenleri |

## Veri ve operasyon

| Kimlik | Gereksinim | Faz | Durum |
| --- | --- | --- | --- |
| D-01 | SQLite migration'ları ve kalıcı işlem durumu | 2 | Tamamlandı |
| D-02 | Önbellek, log ve bildirim altyapısı | 2 | Tamamlandı |
| D-03 | İndirme ve kurulum işlemlerinde iptal/yeniden başlatma | 5–6 | Planlandı |
| D-04 | Yapılandırılmış hata kodları ve destek paketi | 2 ve 10 | Kodlar hazır; paket Faz 10 |
| D-05 | Paket ve marka varlığı köken kaydı | 1 | Tamamlandı |

## Teslim kısıtları

- Admin paneli, hesap sistemi ve bulut senkronizasyonu ilk üretim kapsamı dışıdır.
- Faz 1 gerçek oyun dosyasına yazmaz; yükleme düğmeleri güvenlik motoru
  tamamlanana kadar devre dışıdır.
- Windows 10/11 birincil hedeftir. Diğer işletim sistemleri için davranış
  taahhüdü verilmez.
- Katalog ve haber metinleri sağlayıcı içeriğidir; arayüz metinlerinden ayrı
  yerelleştirilir.
