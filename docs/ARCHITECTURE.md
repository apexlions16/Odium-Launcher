# Mimari

## Modüler monorepo

- `apps/launcher`: Tauri masaüstü kabuğu ve React istemcisi
- `crates/odium-core`: ortak alan tipleri ve hata sözlüğü
- `crates/odium-data`: SQLite migration'ları ve yerel durum deposu
- `crates/odium-manifest`: şema ve imza doğrulama sınırı
- `crates/odium-security`: yol, URL ve güvenlik politikaları
- `crates/odium-downloader`: kesintiye dayanıklı indirme motoru, Faz 5
- `crates/odium-installer`: staging ve atomik kurulum motoru, Faz 6
- `crates/odium-game-detection`: mağaza sağlayıcıları, Faz 3
- `crates/odium-backup`: içerik adresli yedek deposu, Faz 6
- `crates/odium-logging`: yapısal ve maskelenmiş loglama, Faz 2
- `crates/odium-updater`: imzalı launcher güncelleyici, Faz 8
- `packages/ui`: ortak arayüz bileşenleri için ayrılmış alan
- `packages/shared-types`: frontend sınır tipleri için ayrılmış alan
- `packages/localization`: paylaşılabilir çeviri kaynakları için ayrılmış alan
- `tools/odium-publisher`: paket üretme ve imzalama CLI'ı, Faz 9

Admin panel ilk üretim kapsamına dahil değildir ve launcher sürecinden ayrı
tutulur.

## Veri akışı

```mermaid
flowchart LR
  UI["React UI<br/>güvenilmeyen sunum katmanı"]
  IPC["Dar Tauri komutları<br/>tipli istek ve olaylar"]
  APP["Rust uygulama servisleri<br/>politika ve orkestrasyon"]
  DB[("SQLite<br/>işlem ve durum kayıtları")]
  FS["İzinli yerel alanlar<br/>cache, staging, yedek, oyun"]
  NET["HTTPS sağlayıcıları<br/>katalog, manifest, paket"]
  VERIFY["Güvenlik kapısı<br/>şema, imza, hash, yol"]

  UI -->|"niyet + doğrulanmış kullanıcı girdisi"| IPC
  IPC --> APP
  APP --> DB
  APP -->|"timeout + iptal + range"| NET
  NET --> VERIFY
  VERIFY -->|"yalnızca doğrulanmış veri"| APP
  APP -->|"normalize edilmiş, kapsamlı yollar"| FS
  APP -->|"sınırlandırılmış ilerleme olayları"| IPC
  IPC --> UI
```

## Katman sorumlulukları

### Frontend

Navigasyon, erişilebilirlik, form doğrulamasının ilk katmanı, sorgu önbelleği ve
işlem durumunun sunumundan sorumludur. Keyfî dosya yolu yazamaz, shell komutu
çalıştıramaz ve manifesti güvenilir ilan edemez.

Tarayıcı geliştirme önizlemesindeki URL kontrolü yalnızca kullanıcı deneyimi
korumasıdır. Paketli uygulamada dış bağlantı açma yetkisi frontend'e verilmez;
UI yalnızca `open_trusted_external_url` komutuna niyet gönderir.

### Rust backend

Oyun algılama, imza ve hash doğrulama, indirme, staging, yedek, rollback,
veritabanı işlemleri, güvenli dış URL açma ve ayrıcalıklı yardımcı sürecin
politika kararlarından sorumludur.

`open_trusted_external_url`, URL'yi `odium-security` içindeki tek izinli host
politikasıyla doğrular ve ancak bundan sonra Rust tarafındaki Tauri opener
entegrasyonunu çağırır. Bu karar JavaScript doğrulamasına güvenmez.

### Veri katmanı

SQLite migration'ları, işlem durumu ve kurtarma noktalarının tek gerçek
kaynağıdır. Dosya sistemi değişikliği ile veritabanı kaydı aynı işlem kimliği
üzerinden bağlanır; yarım işlemler açılışta uzlaştırılır.

Faz 2'de frontend ayarları doğrudan tarayıcı depolamasına yazılmaz. Zod ile
doğrulanan tipli IPC sözleşmesi `odium-data` içindeki `Preferences` belgesine
ulaşır. Pencere durumu, cache, bildirim ve operasyon kayıtları ayrı SQLite
tablolarında tutulur.

Faz 3'te mağaza discovery ayrıntıları `odium-game-detection` içinde kalır.
`GameStoreProvider` yalnızca doğrulanmış `DetectedGame` kayıtları üretir.
Frontend registry veya keyfi oyun yolu okuyamaz. Otomatik snapshot ile manuel
yollar `odium-data` tarafından ayrı yaşam döngüleriyle saklanır.

## Temel arayüzler

`GameStoreProvider` mağaza keşfi ve başlatma bilgisini tek sözleşmede toplar.
`DownloadProvider` kaynak URL üretimini indirme motorundan ayırır.
`InstallationPlan` yalnızca izinli dosya operasyonlarını taşır; komut veya
script alanı içermez.
