# Faz 3 — Oyun Algılama

## Teslim edilen sınırlar

- Ortak, genişletilebilir `GameStoreProvider` sözleşmesi
- Steam registry keşfi, `libraryfolders.vdf`, ikincil kütüphaneler ve
  `appmanifest_*.acf` doğrulaması
- Epic Games `.item` manifestleri; uygulama adı, katalog kimliği, namespace,
  kurulum yolu ve eksik kurulum kontrolü
- GOG oyun kayıtları ile Windows uninstall kayıtlarından ürün kimliği ve kurulum
  yolu keşfi
- Native klasör seçici üzerinden manuel kurulum doğrulaması
- SQLite üzerinde otomatik tarama snapshot'ı ve kalıcı manuel yollar
- React Kütüphane ekranında gerçek tarama, hata durumu ve manuel klasör akışı

## Güven sınırı

Frontend dosya sistemi veya registry erişimi almaz. Yalnızca `scan_games`,
`get_detected_games`, `get_detectable_games` ve `add_manual_game` komutlarına
niyet gönderir. Mağaza kayıtları ve seçilen klasörler Rust backend tarafından
doğrulanır.

Bir kurulumun geçerli sayılması için:

1. Güvenilir oyun tanımındaki mağaza kimliği manifest ile eşleşmelidir.
2. Kurulum yolu canonical hale getirilmeli ve beklenen kök içinde kalmalıdır.
3. Beklenen executable bulunmalıdır.
4. Temel dosyalar bulunmalıdır.
5. En az iki dosyadan oluşan desteklenen imzalardan biri eşleşmelidir.
6. İmza tanımı dosya boyutu, SHA-256 ve varsa mağaza build kimliğini doğrulamalıdır.

Tek başına klasör adı, kullanıcı tarafından gönderilen yol veya mağaza manifesti
yeterli kanıt değildir. VDF ve JSON manifestleri 4 MiB ile sınırlandırılır.
VDF ayrıştırıcısı tekrar eden anahtarları ve 64 seviyeden derin yapıları reddeder.
Oyun dosyaları capability tabanlı dizin handle'ları üzerinden, her ara dizin ve
son dosya için link takibi kapalı şekilde açılır; boyut ve hash aynı açık handle
üzerinden okunur.

## Sağlayıcı davranışları

### Steam

Windows registry'nin kullanıcı ve 32/64 bit makine görünümleri kontrol edilir.
Ana Steam yolu ile `libraryfolders.vdf` içindeki ek kütüphaneler birleştirilir.
Manifestte App ID, kurulu durum bayrağı, install directory ve build ID okunur.
Başlatma hedefi `steam://rungameid/{app_id}` biçimindedir.

### Epic Games

`%PROGRAMDATA%\Epic\EpicGamesLauncher\Data\Manifests` altındaki `.item` dosyaları
okunur. `AppName`, `CatalogItemId` ve `CatalogNamespace` birlikte eşleşmeden
kurulum kabul edilmez. Eksik kurulum işaretli kayıtlar atlanır. Tek bir bozuk
manifest güvenli bir issue üretir; diğer geçerli manifestlerin taranmasını kesmez.

### GOG

`GOG.com\Games` ve Windows uninstall registry görünümleri desteklenen ürün
kimlikleri için taranır. Registry executable değeri varsa ayrıca doğrulanır.

## Yerel veri

Faz 3 ile migration sürümü 9'a çıktı:

| Sürüm | Tablo | Sorumluluk |
| --- | --- | --- |
| 7 | `detected_games` | Proje, mağaza ve mağaza oyun kimliği |
| 8 | `game_installations` | Doğrulanmış kurulum payload'ı ve doğrulama zamanı |
| 9 | `manual_game_paths` | Kullanıcının doğrulanmış manuel oyun yolu |

Otomatik tarama tek transaction içinde snapshot'ı değiştirir ve manuel kayıtları
korur. Tarama ayrıca kalıcı operasyon günlüğünde `DetectGame` işlemi olarak
başlatılır ve tamamlandı/başarısız durumuna geçirilir.
Otomatik kayıtlar listeleme anında snapshot payload'ından okunmaz; Steam/Epic/GOG
sağlayıcıları güncel registry/manifest/build verisini yeniden tarar ve güvenilir
dosya imzasıyla eşleştirir. Manuel yollar her okunmadan önce yeniden doğrulanır;
doğrulamayı kaybeden manuel kayıt ayrıca snapshot'tan kaldırılır.

## Güncel yerleşik oyun tanımı

İlk güvenilir yerleşik tanım MiSide Steam sürümüdür (`App ID 2527500`, build
`19029065`). Tanım `MiSideFull.exe` ve `globalgamemanagers` için sabit boyut ve
SHA-256 değerlerini birlikte zorlar. Kütüphane tercihlerde otomatik tarama açıksa
arka planda taranır; kartın mağaza/build/durum alanları algılanan kurulumdan
türetilir ve desteklenen build kart ile detay ekranında gösterilir. Epic ve GOG
sağlayıcıları aynı sözleşme üzerinden hazırdır; ek oyun
kimlikleri Faz 4'te imzalı katalog tanımlarından beslenecektir.

## Bağımlılık kaynakları

- [Tauri dialog eklentisi](https://docs.rs/tauri-plugin-dialog/latest/tauri_plugin_dialog/)
- [winreg 0.56](https://docs.rs/crate/winreg/latest)
- [RustCrypto SHA-2](https://docs.rs/sha2/latest/sha2/)
- [MiSide Steam mağaza kaydı](https://store.steampowered.com/app/2527500/MiSide/)
