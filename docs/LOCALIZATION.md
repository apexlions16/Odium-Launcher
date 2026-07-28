# Yerelleştirme Politikası

Türkçe, Faz 1'in etkin ürün dilidir. Arayüz metinleri `react-i18next` üzerinden
`src/locales/tr.json` dosyasından gelir; `en.json` aynı anahtar sözleşmesini
koruyan İngilizce hazırlık kaynağıdır.

Katalog, proje açıklaması, durum etiketi ve haber metni arayüz metni değil,
sağlayıcı içeriğidir. Faz 1 mock sağlayıcısı yalnızca `tr` içerik kümesi
sunmaktadır. Bu nedenle İngilizce seçici, İngilizce katalog/haber eşliği
tamamlanana kadar kullanıcıya açılmaz. Böylece yarı Türkçe yarı İngilizce bir
ürün durumu oluşturulmaz.

İngilizceyi etkinleştirme kapısı:

1. Katalog ve haber API'ları istenen locale'i kabul etmeli.
2. Her proje için Türkçe ve İngilizce içerik eşliği otomatik denetlenmeli.
3. Eksik içerikte belgelenmiş fallback davranışı uygulanmalı.
4. Arayüz anahtar eşliği ve görsel taşma testleri geçmeli.
5. Ardından Ayarlar sayfasındaki dil seçicinin kilidi kaldırılmalı.
