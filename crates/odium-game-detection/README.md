# odium-game-detection

Odium Launcher'ın güvenilir oyun keşfi sınırıdır. Steam registry/VDF,
Epic Games manifest, GOG registry/uninstall ve manuel klasör sağlayıcılarını
ortak `GameStoreProvider` sözleşmesinde toplar.

Kurulumlar mağaza kimliği, canonical yol, executable, temel dosyalar ve en az iki
dosyalı sürüm imzası eşleşmeden döndürülmez. Sağlayıcılar oyun dosyasına yazmaz,
DRM veya lisans mekanizmasına müdahale etmez.
