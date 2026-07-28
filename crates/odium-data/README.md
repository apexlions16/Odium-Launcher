# odium-data

Odium Launcher'ın SQLite tabanlı yerel durum sınırıdır. Tercihler, pencere
durumu, sağlayıcı cache'i, bildirimler ve kurtarılabilir işlem kayıtlarını
frontend'den bağımsız biçimde yönetir.

Her açılışta bütünlük denetimi yapılır. Bozuk veritabanları silinmez; kurtarma için
zaman damgalı karantina dosyasına taşınır. İşlem uzlaştırması ve ilgili bildirim
tek transaction içinde kalıcılaştırılır.
