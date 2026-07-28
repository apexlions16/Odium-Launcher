# Uygulanabilir Geliştirme Planı

## Faz 0: Araştırma ve teknik tasarım

Marka incelemesi, mimari, tehdit modeli, manifest şeması, monorepo ve risk
kaydını oluştur. Çıkış ölçütü: güvenlik sınırları ve sorumluluklar belgeli.

## Faz 1: Çalışan arayüz temeli

Tauri 2, React, TypeScript, Tailwind, routing, i18n, erişilebilir özel başlık
çubuğu, daraltılabilir sidebar, ana sayfa, kütüphane, keşfet, indirmeler,
haberler, topluluk, destek, ayarlar ve örnek proje detayı. Çıkış ölçütü:
uygulama açılır, bütün ana rotalar gezilir, 1366×768'de taşmaz.

## Faz 2: Yerel veri ve uygulama yaşam döngüsü

SQLite migration'ları, ayarlar, pencere durumu, cache, yapısal log, bildirim,
çökme sonrası uzlaştırma. Çıkış ölçütü: yeniden açılışta durum korunur.

**Tamamlandı — 28 Temmuz 2026.** Altı migration, Rust tarafından doğrulanan
tercihler, ekran değişikliklerine dayanıklı pencere geri yükleme, çevrimdışı
cache kaydı, tekilleştirilebilir/arşivlenebilir kalıcı bildirimler, atomik yarım
işlem uzlaştırması, bozuk veritabanı karantinası, 5 MiB boyut sınırlı ve pipeline
genelinde maskelenmiş JSONL log, tek örnek ve sistem tepsisi yaşam döngüsü teslim
edildi.

## Faz 3: Oyun algılama

`GameStoreProvider`, Steam, Epic, GOG ve doğrulanmış manuel yol. Çıkış ölçütü:
yanlış klasör reddedilir, yasal kurulumlar güvenilir sinyallerle bulunur.

**Tamamlandı — 28 Temmuz 2026.** Windows registry ve mağaza manifest keşfi,
güvenli VDF/JSON ayrıştırma, çoklu dosya imzası, native manuel klasör seçici,
üç SQLite migration ve gerçek Kütüphane tarama akışı teslim edildi. Yerleşik
MiSide Steam tanımı çalışır; yeni mağaza kimlikleri Faz 4'te imzalı katalogdan
gelecektir.

## Faz 4: Katalog ve manifest güveni

ETag cache, JSON Schema ve Zod sınırı, Ed25519 doğrulama, anahtar rotasyonu,
çevrimdışı katalog. Çıkış ölçütü: bozuk ve imzasız manifest reddedilir.

## Faz 5: İndirme motoru

Range request, parça günlüğü, pause/resume, backoff, ayna geçişi, hız ve eşzaman
limiti, disk kontrolü. Çıkış ölçütü: süreç kapanması ve bağlantı kesintisinden
sonra doğrulanmış indirme devam eder.

## Faz 6: Kurulum, yedek ve kaldırma

Staging, izinli plan yürütücüsü, içerik adresli yedek, atomik replacement,
rollback, repair ve uninstall. Çıkış ölçütü: hata enjeksiyonunda orijinal dosya
geri gelir.

## Faz 7: Oyun güncellemesi ve delta

Build geçmişi, etkilenen dosya analizi, paket bileşeni güncellemesi ve delta
patch. Çıkış ölçütü: uyumsuz build'e otomatik yazma yapılmaz.

## Faz 8: Launcher güncelleyici

İmzalı stable/beta kanalları, zorunlu minimum sürüm ve başarısız güncellemeden
kurtarma.

## Faz 9: Publisher CLI

`scan`, `diff`, `package`, `validate`, `sign`, `publish`, `verify-remote` ve
`rollback-release`. Özel anahtar yalnızca yayın ortamında bulunur.

## Faz 10: Güvenlik ve performans

Path traversal, zip bombası, symlink, TOCTOU, yetki ve CSP testleri; açılış,
bellek, hash ve kurulum performans raporu.

## Faz 11: Test ve yayın

Windows 10/11 matrisi, DPI ve düşük çözünürlük, kesintili ağ, disk dolması,
Defender, NSIS installer ve imzalı CI/CD artifact'ı.
