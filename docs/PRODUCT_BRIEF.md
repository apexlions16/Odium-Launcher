# Ürün Özeti ve Teknik Varsayımlar

## Özet

Odium Launcher yalnızca bir mod listesi değildir. Yasal olarak kurulmuş oyunları
bulur, oyun sürümünü tanır, Odium tarafından yayınlanan Türkçe dublaj ve
yerelleştirme paketlerini doğrular, indirir, kurar, günceller, onarır ve güvenli
biçimde kaldırır. Kullanıcı hesabı temel işlevler için zorunlu değildir.

Platformun temel ilkesi şudur: frontend niyet bildirir, Rust güvenlik kararını
verir, işlem günlüğü sonucu kanıtlar. Uzaktan gelen hiçbir veri güvenilir kabul
edilmez.

## Teknik varsayımlar

- İlk üretim hedefi x86_64 Windows 10 ve Windows 11'dir.
- Tauri 2 kabuğu, React 19 arayüzü ve Rust stable MSVC kullanılır.
- İlk dil Türkçedir; bütün görünür metinler i18n kaynaklarında tutulur.
- Katalog ve haberler HTTPS üzerinden önbelleklenebilir JSON olarak gelir.
- Manifest imzası Ed25519 ile doğrulanır; güvenilen açık anahtarlar launcher
  sürümüyle dağıtılır ve anahtar kimliğiyle döndürülebilir.
- Paket bütünlüğü SHA-256 ile başlar. İçerik adresli yedek deposunda aynı hash
  işlevi kullanılır. BLAKE3 daha sonra performans ölçümüyle değerlendirilebilir.
- SQLite uygulama veri dizininde tutulur. Oyun klasörüne veritabanı yazılmaz.
- Faz 1 gerçek oyun dosyalarını değiştirmez. Kurulum motoru güvenlik sınırları
  tamamlanmadan eylem düğmeleri demo durumunda kalır.
- Uzak telemetri varsayılan olarak kapalıdır.
- Microsoft Store ve Xbox App, izin ve paket sahipliği farklılıkları nedeniyle
  ilk oyun algılama sürümünün dışında kalır.

## Başarı ölçütü

Kullanıcı hesabı açmadan desteklenen oyunu bulabilmeli, uyumlu paketi kesintiye
dayanıklı biçimde indirebilmeli, doğrulanmış ve geri alınabilir bir işlemle
kurabilmeli, oyunu güncellediğinde uyumluluk durumunu görebilmeli ve mod
kaldırıldığında orijinal dosyalarına dönebilmelidir.

