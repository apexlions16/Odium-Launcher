# Faz 1 Bağımlılıkları

Sürümler 28 Temmuz 2026 tarihinde paket kayıtları ve resmî dokümantasyonla
doğrulandı. Kilit dosyaları tam bağımlılık ağını sabitler.

## Çalışma zamanı

| Paket | Sürüm | Sorumluluk |
| --- | ---: | --- |
| React / React DOM | 19.2.8 | Arayüz |
| React Router | 8.3.0 | İstemci rotaları ve lazy sayfalar |
| TanStack Query | 5.101.4 | Gelecek katalog ve IPC sorgu önbelleği |
| Zustand | 5.0.14 | Yerel arayüz tercihleri |
| Motion | 12.43.0 | Erişilebilir ve azaltılabilir geçişler |
| Tailwind CSS | 4.3.3 | Token tabanlı stil katmanı |
| Zod | 4.4.3 | Mock katalog ve gelecek ağ sınırı doğrulaması |
| i18next / react-i18next | 26.3.6 / 17.0.11 | Türkçe öncelikli i18n |
| React Hook Form | 7.83.0 | İlerleyen ayar ve doğrulama formları |
| Phosphor Icons | 2.1.10 | Tek tip ikon ailesi |
| Tauri JS API | 2.11.1 | Dar pencere API'si |

## Geliştirme

| Paket | Sürüm | Sorumluluk |
| --- | ---: | --- |
| TypeScript | 6.0.3 | Sıkı statik tip kontrolü |
| Vite | 8.1.5 | Geliştirme ve üretim build'i |
| Tauri CLI | 2.11.4 | Masaüstü build ve ikon üretimi |
| ESLint | 10.8.0 | Kod standardı kontrolü |
| Vitest | 4.1.10 | Frontend birim testleri |
| Testing Library React | 16.3.2 | Davranış odaklı bileşen testleri için temel |

TypeScript 7.0.2 paket kaydında güncel olsa da `typescript-eslint` 8.65.0'ın
ilan ettiği `<6.1` sınırının dışındadır. Uyumsuz kurulumu zorlamak yerine
desteklenen en güncel TypeScript 6 sürümü seçilmiştir.

React Router 7 serisindeki açık yönlendirme, XSS ve RSC duyuruları nedeniyle
DOM API'lerini doğrudan sunan, taramada etkilenmeyen 8.3.0 paketi kullanılmıştır.

## Rust

| Crate | Sürüm | Sorumluluk |
| --- | ---: | --- |
| tauri | 2.11.5 | Masaüstü runtime |
| tauri-build | 2.6.3 | Build-time Tauri üretimi |
| tauri-plugin-opener | 2.5.4 | Rust doğrulamasından sonra sistem URL açma |
| serde | 1.0 | Tipli IPC ve manifest modelleri |
| thiserror | 2.0 | Alan hata tipleri |
| url | 2.5 | Güvenilir URL ayrıştırma |
