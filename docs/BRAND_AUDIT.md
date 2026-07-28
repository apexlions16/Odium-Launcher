# Odium Studio Marka İncelemesi

İnceleme tarihi: 28 Temmuz 2026  
Kaynak: <https://odiumtr.com/>

## Bulgular

- Ana söylem: “Oyunların Türkçe sesi.”
- Marka karakteri: siyah-beyaz, sade, editoryal, profesyonel ve topluluk odaklı.
- Resmî site zeminleri: `#0B0C0B`, `#0F100F`, `#141513`, `#1A1B19`.
- Metinler: `#F4F4F1`, `#A7A8A3`, `#6B6D67`.
- Ana vurgu: saf beyaz. Site doygun bir marka rengi kullanmıyor.
- Durum renkleri düşük doygunlukta yeşil, mavi-gri ve amber tonlarında.
- Tipografi yaklaşımı: başlıklarda Space Grotesk, gövdede Inter, teknik
  etiketlerde JetBrains Mono.
- Köşe sistemi: 8, 12, 16 ve 22 pikselden oluşan yumuşak ölçek.
- Projeler oyun ve animasyon olarak iki ana gruba; “Resmî İş” ve “Fan Yapımı”
  bağlamlarına ayrılıyor.
- Proje kartları başlık, kısa açıklama, stüdyo/mağaza etiketleri ve tamamlanma
  durumu taşıyor.
- Topluluk kanalları: Discord, YouTube, Instagram, X ve resmî site.

## Launcher'a uyarlama

Launcher, sitenin siyah-beyaz kimliğini korur. İşlem durumlarını anlaşılır
kılmak için site üzerindeki düşük doygunluklu durum renkleri semantik token
olarak genişletilir. Resmî site logosu ve proje kapakları yalnızca geliştirme
önizlemesinde, kaynak adresleri belgelenerek kullanılır.

## Varlık notu

`apps/launcher/public/brand` ve `apps/launcher/public/projects` altındaki
dosyalar Odium'un resmî sitesinden alınmıştır. Üçüncü taraf oyun kapaklarının
nihai launcher dağıtımında kullanım yetkisi yayın öncesi ayrıca teyit
edilmelidir. Dosya bazlı kaynak URL'leri ve hash'ler
[`apps/launcher/public/ASSET_PROVENANCE.md`](../apps/launcher/public/ASSET_PROVENANCE.md)
belgesinde kayıtlıdır.
