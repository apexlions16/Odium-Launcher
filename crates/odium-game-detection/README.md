# odium-game-detection

Odium Launcher'ın güvenilir oyun keşfi sınırıdır. Steam registry/VDF,
Epic Games manifest, GOG registry/uninstall ve manuel klasör sağlayıcılarını
ortak `GameStoreProvider` sözleşmesinde toplar.

Kurulumlar mağaza kimliği, canonical yol, executable, temel dosyalar, kabul edilen
build kimliği ve en az iki dosyalı SHA-256/boyut imzası eşleşmeden döndürülmez.
Dosyalar link takibi kapalı capability handle'larıyla açılır ve aynı handle
üzerinden doğrulanır. Sağlayıcılar oyun dosyasına yazmaz, DRM veya lisans
mekanizmasına müdahale etmez.
