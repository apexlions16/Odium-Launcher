# ADR 0002: İmzalı veri odaklı manifestler

Durum: Kabul edildi  
Tarih: 2026-07-28

## Karar

Yeni oyun desteği, launcher koduna gömülü scriptlerle değil, şeması sabit ve
Ed25519 ile imzalanmış manifestlerle tanımlanır. Operasyonlar kapalı bir enum
listesidir.

## Sonuç

Publisher ve launcher aynı canonical JSON ve şema sürümü kurallarını
uygulamalıdır. Bilinmeyen şema sürümü veya operasyon reddedilir.

