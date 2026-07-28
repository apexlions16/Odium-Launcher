# Değişiklik Günlüğü

## [0.1.0] - 2026-07-28

### Eklendi

- Faz 0 mimari, risk, marka ve yol haritası belgeleri
- İmzalı proje manifesti için ilk JSON Schema taslağı
- Tauri 2, React, TypeScript ve Tailwind CSS tabanlı Faz 1 uygulama kabuğu
- Ana sayfa, kütüphane, keşfet, indirmeler, haberler, topluluk, destek ve
  ayarlar rotaları
- SQLite tabanlı Faz 2 yerel veri deposu ve altı migration
- Kalıcı tercihler, pencere durumu, cache, bildirim ve işlem uzlaştırma kayıtları
- Günlük ve 5 MiB sınırında dönen, tüm log pipeline'ında kişisel kullanıcı
  yollarını maskeleyen yapısal JSONL loglar
- Tek uygulama örneği, sistem tepsisi ve pencere geri yükleme yaşam döngüsü
- Rust IPC'ye bağlı bildirim merkezi ve ayar kalıcılığı
- Bozuk SQLite karantinası, atomik işlem uzlaştırması ve bildirim
  tekilleştirme/arşivleme
- Faz 3 `GameStoreProvider` mimarisi; Steam, Epic Games ve GOG discovery
- Çoklu dosya imzalı manuel oyun klasörü doğrulaması ve native klasör seçici
- Algılanan oyunlar, kurulumlar ve manuel yollar için SQLite migration 7–9
- Gerçek Rust IPC verisiyle çalışan Kütüphane tarama ve hata durumları
- MiSide build `19029065` için çoklu boyut/SHA-256 imzası, capability tabanlı
  link/TOCTOU koruması, bozuk Epic kayıt izolasyonu ve manuel yol yeniden doğrulama
