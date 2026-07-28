# Tehdit Modeli

## Korunan varlıklar

- Kullanıcının orijinal oyun dosyaları ve kayıtları
- Odium paketlerinin bütünlüğü ve yayın kimliği
- Launcher güncelleme zinciri
- Yerel ayarlar, loglar ve indirilen paketler
- Publisher özel imzalama anahtarları

## Güven sınırları

1. WebView içeriği ayrıcalıksızdır.
2. Tauri IPC girdileri güvenilmeyen kullanıcı girdisi gibi doğrulanır.
3. Ağdan gelen katalog, manifest, haber ve paketler güvenilmeyen veridir.
4. Oyun klasörü başka süreçler ve mod yöneticileri tarafından değiştirilebilir.
5. Publisher özel anahtarı launcher deposunun ve kullanıcı cihazının dışındadır.

## Başlıca riskler ve kontroller

| Risk | Etki | Temel kontrol |
| --- | --- | --- |
| Sahte veya değiştirilmiş manifest | Keyfî dosya değişikliği | Ed25519 imzası, anahtar kimliği, şema doğrulama |
| Path traversal veya symlink kaçışı | Oyun dışına yazma | Canonical path, izinli kök, link reddi, yeniden doğrulama |
| Bozuk veya kötü amaçlı arşiv | Disk tüketimi, dosya saldırısı | Boyut ve dosya sayısı limiti, hash, zip bombası oranı |
| Yarım kurulum | Oyunun açılamaması | Staging, işlem günlüğü, atomik değişim, rollback |
| TOCTOU | Doğrulanan dosyanın değişmesi | Dosya tanıtıcısı tabanlı işlem, yeniden hash, oyun kilidi |
| İki eşzamanlı kurulum | Kayıt ve dosya bozulması | Oyun kimliği başına süreçler arası kilit |
| Token veya kişisel veri sızıntısı | Gizlilik ve hesap riski | Credential Manager, log maskeleme, varsayılan kapalı telemetri |
| Kötü dış bağlantı | Kimlik avı | HTTPS ve alan adı allowlist'i, Rust üzerinden açma |
| Güncelleme tedarik zinciri | Launcher ele geçirilmesi | İmzalı updater artifact'ı, minimum sürüm politikası |
| Disk dolması | Yarım indirme/kurulum | Ön alan hesabı, rezerv pay, hata sınıflandırması |

## Kabul edilmeyen davranışlar

- Manifest üzerinden PowerShell, CMD, BAT veya keyfî executable çalıştırma
- İmzası doğrulanmamış paketi deneysel modda dahi kurma
- Oyun kayıt klasörlerine yazma
- DRM atlatma, lisans üretme veya korsan kopyayı meşru gösterme
- Dağıtım hakkı bulunmayan orijinal oyun dosyalarını paketleme

