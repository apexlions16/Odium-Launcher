# Risk Kaydı

| Kimlik | Risk | Olasılık | Etki | Azaltım |
| --- | --- | --- | --- | --- |
| R-01 | Oyun güncellemesi modu geçersiz kılar | Yüksek | Yüksek | Çoklu build imzası, etkilenen dosya geçmişi |
| R-02 | Paket barındırma maliyeti ve kesinti | Orta | Yüksek | Sağlayıcı soyutlaması, range ve ayna |
| R-03 | Üçüncü taraf görsel kullanım hakkı | Orta | Orta | Yayın öncesi varlık envanteri ve izin kaydı |
| R-04 | Antivirüs yanlış pozitifi | Orta | Yüksek | Kod imzası, sabit davranış, keyfî script yasağı |
| R-05 | Korumalı oyun klasöründe izin sorunu | Yüksek | Orta | Sınırlı ayrıcalıklı helper, işlem bazlı yükseltme |
| R-06 | Eski yedeklerin disk tüketimi | Orta | Orta | İçerik adresleme, görünür kota ve güvenli temizlik |
| R-07 | Mağaza manifest formatı değişir | Orta | Orta | Provider sınırı, fixture tabanlı ayrıştırıcı testleri |
| R-08 | İmza anahtarı sızar | Düşük | Kritik | Çevrimdışı/CI secret, key ID, iptal ve rotasyon |
| R-09 | Uzun işlemde uygulama kapanır | Orta | Yüksek | Kalıcı durum makinesi ve açılış uzlaştırması |
| R-10 | UI yoğun listelerde yavaşlar | Orta | Orta | Sanallaştırma, lazy route ve olay hız sınırlama |

