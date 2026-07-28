# Faz 2 — Yerel Veri ve Uygulama Yaşam Döngüsü

## Teslim edilen sınırlar

- `odium-data`: versioned SQLite migration ve tipli genel depo API'si
- `odium-logging`: kişisel yol maskeleme ve günlük JSONL rotasyonu
- Tauri: tek örnek, tray, pencere kaydetme/geri yükleme ve açılış uzlaştırması
- React: Zod doğrulamalı tercih IPC'si ve kalıcı bildirim merkezi

## SQLite şeması

| Sürüm | Tablo | Sorumluluk |
| --- | --- | --- |
| 1 | `preferences` | Tek, atomik kullanıcı tercih belgesi |
| 2 | `window_state` | Ana pencere konumu, boyutu ve büyütülmüş durum |
| 3 | `cache_entries` | ETag, payload, süre ve stale bilgisi |
| 4 | `notifications` | Kalıcı okunmuş/okunmamış uygulama bildirimleri |
| 5 | `operations` | Çökme sonrası uzlaştırılabilen işlem günlüğü |
| 6 | `notifications` genişletmesi | Olay konusu, tekilleştirme anahtarı, değişkenler ve arşiv durumu |

Windows'ta veritabanı Tauri'nin uygulamaya özel yerel veri klasöründeki
`odium-launcher.db` dosyasına yazılır. Frontend dosya yolunu öğrenmez ve
SQLite'a doğrudan bağlanmaz.

## IPC sözleşmesi

- `get_preferences`
- `save_preferences`
- `get_unread_notifications`
- `mark_notification_read`
- `archive_notification`
- `health_check`

Rust, eşzamanlı indirme sayısı ve hız limiti gibi değerleri yazmadan önce tekrar
doğrular. React tarafında aynı payload Zod ile kontrol edilir. IPC hataları ham
dosya yolu yerine `ODIUM-DATA-012` destek kodunu döndürür.

## Yaşam döngüsü

Uygulama açılışta yarım kalmış `running` işlemleri `interrupted` durumuna
çevirir ve aynı SQLite transaction'ında `ODIUM-RECOVERY-011` bildirimini üretir.
İşlemler normal tamamlanma veya hata durumuna geçirilebilir. Kritik işlem
başlangıcından önce SQLite bütünlük denetimi yapılır; bozuk bir veritabanı
silinmeden zaman damgalı bir karantina dosyasına taşınır ve temiz depo oluşturulur.

Pencere kapanırken konum/boyut kaydedilir. Kayıtlı koordinatlar bağlı ekranlardan
en az birinde görünmüyorsa pencere merkezlenir. Tercih `tray` ise pencere gizlenir;
`tray-while-downloading` davranışı kalıcı işlem günlüğündeki etkin indirmeleri
kullanır.

İkinci launcher süreci açıldığında kapanır ve mevcut pencere görünür/odaklı hale
getirilir.

## Loglama

Loglar günlük `odium-launcher.YYYY-MM-DD.NNN.jsonl` dosyalarına yazılır. Her dosya
5 MiB ile sınırlandırılır ve en fazla 14 dosya tutulur. `LogRedactor`, ters veya
düz bölü işareti kullanan Windows kullanıcı yollarını tüm yapısal log pipeline'ında
`<USER_HOME>` olarak maskeler. Varsayılan filtre uygulama
modüllerinde `info`, diğer bağımlılıklarda `warn` seviyesidir; geliştirme
ortamında `ODIUM_LOG` ile değiştirilebilir.
