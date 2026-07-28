# Odium Launcher

Odium Launcher, Odium Studio'nun Türkçe dublaj ve yerelleştirme projelerini
oyunculara güvenli, güncellenebilir ve geri alınabilir biçimde ulaştırmak için
geliştirilen Windows öncelikli masaüstü uygulamasıdır.

Bu depo Faz 0 teknik tasarımını, Faz 1 çalışan arayüz temelini, Faz 2 yerel
veri/uygulama yaşam döngüsünü ve Faz 3 oyun algılama motorunu içerir. Mod indirme
ve kurulum eylemleri bilinçli
olarak gerçek oyun dosyalarına dokunmaz; sonraki fazlarda imzalı manifest,
bütünlük doğrulama, staging, yedek ve rollback sınırları tamamlandıktan sonra
etkinleştirilecektir.

## Gereksinimler

- Node.js 22 veya üstü
- npm 10 veya üstü
- Rust stable MSVC toolchain
- Microsoft C++ Build Tools
- Microsoft Edge WebView2

Windows geliştirme ön koşulları için
[Tauri 2 belgesini](https://v2.tauri.app/start/prerequisites/) izleyin.

## Çalıştırma

```powershell
npm install
npm run dev
```

Tauri masaüstü penceresi:

```powershell
npm run tauri -- dev
```

Doğrulama:

```powershell
npm run typecheck
npm run lint
npm test
npm run build
npm run check:rust
```

## Belgeler

- [Ürün özeti ve varsayımlar](docs/PRODUCT_BRIEF.md)
- [Mimari ve veri akışı](docs/ARCHITECTURE.md)
- [Tehdit modeli](docs/THREAT_MODEL.md)
- [Geliştirme planı](docs/ROADMAP.md)
- [Gereksinim izlenebilirliği](docs/REQUIREMENTS.md)
- [Faz 1 bağımlılıkları](docs/PHASE_1_DEPENDENCIES.md)
- [Faz 2 yerel veri ve yaşam döngüsü](docs/PHASE_2_LOCAL_STATE.md)
- [Faz 3 oyun algılama](docs/PHASE_3_GAME_DETECTION.md)
- [Test ve görsel doğrulama](docs/TESTING.md)
- [Yerelleştirme politikası](docs/LOCALIZATION.md)
- [Marka incelemesi](docs/BRAND_AUDIT.md)
- [Manifest şeması](schemas/project-manifest.schema.json)
