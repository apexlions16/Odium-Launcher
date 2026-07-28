# Test ve Görsel Doğrulama

## Otomatik doğrulama

Depo kökünde:

```powershell
npm run typecheck
npm run lint
npm test
npm run build
npm audit --audit-level=high
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
npm run tauri -- build --debug --no-bundle
```

Faz 2 masaüstü smoke testi ayrıca ikinci uygulama sürecinin tek örnek eklentisi
tarafından kapatıldığını, birincil sürecin zarif kapandığını ve gerçek uygulama
veri alanında SQLite ile JSONL log dosyalarının oluştuğunu doğrular.

Faz 3 fixture testleri Steam ikincil kütüphane VDF'sini, Steam appmanifest'ini,
Epic `.item` manifestini, GOG registry modelini, SHA-256 destekli çoklu dosya
imzasını ve SQLite snapshot/manuel yol ayrımını public API üzerinden doğrular.

## Duyarlı görünüm matrisi

| Görünüm | Beklenti | 28 Temmuz 2026 sonucu |
| --- | --- | --- |
| 1024×640 | Tauri minimumu; kompakt yan menü, yatay taşma yok | Görsel smoke test geçti |
| 1366×768 | Birincil dizüstü hedefi; ana eylemler ilk görünümde | Görsel smoke test geçti |
| 1440×900 | Varsayılan pencere; geniş içerik düzeni | Tauri yapılandırması doğrulandı |
| 1920×1080 | İçerik maksimum genişlikte ortalanır | Görsel smoke test geçti |

Görsel kanıtlar aynı klasörde `odium-home-1024.png`,
`odium-home-1366.png` ve `odium-home-1920.png` adlarıyla saklanır:
`C:\Users\hasan\.codex\visualizations\2026\07\28\019fa95a-c0d8-7322-8415-7c58c9a85d2b`

## Tekrarlanabilir masaüstü smoke testi

1. `npm run tauri -- dev` ile uygulamayı açın.
2. Pencereyi 1024×640, 1366×768 ve 1440×900 boyutlarında kontrol edin.
3. Başlık çubuğunun sürükleme/küçültme/büyütme işlevlerini deneyin.
4. Tüm navigasyon hedeflerini klavyeyle dolaşın; odak göstergesi kaybolmamalı.
5. Kütüphane filtrelerini, aramayı, kart/liste görünümünü ve ayar anahtarlarını
   deneyin.
6. Yükleme eylemlerinin Faz 1'de devre dışı kaldığını doğrulayın.
7. Discord veya mağaza bağlantısının yalnızca izinli `https` adreslerinde
   açıldığını doğrulayın.
8. Bir ayarı değiştirip uygulamayı kapatın; tekrar açıldığında değerin ve pencere
   konumunun geri geldiğini doğrulayın.
9. Bildirim panelinin okunmamış kayıtları gösterdiğini ve tıklanan kaydı kalıcı
   olarak okundu işaretlediğini doğrulayın.
10. Bir bildirimi arşivleyip panelden kaldırıldığını doğrulayın.
11. İkinci monitörde kaydedilmiş pencere durumuyla tek monitörde açılışı deneyin;
    pencere görünür alanda merkezlenmelidir.
12. Ayrı bir test profilinde bozuk SQLite dosyasının `.corrupt-*` adıyla
    karantinaya alındığını ve uygulamanın temiz depoyla açıldığını doğrulayın.
13. Kütüphane ekranında taramayı çalıştırın; kurulu MiSide Steam kopyası App ID,
    executable ve temel Unity dosyaları eşleştiğinde görünmelidir.
14. “Klasörden Bul” ile yanlış bir klasör seçin; `ODIUM-GAME-005` hatası
    gösterilmeli ve yol kaydedilmemelidir.
15. Doğru MiSide klasörünü manuel seçin, uygulamayı yeniden açın ve doğrulanmış
    kurulumun korunduğunu kontrol edin.

Gerçek indirme/kurulum, bozuk ağ ve rollback senaryoları ilgili motorların
geldiği Faz 5–7 test planlarına eklenir.
