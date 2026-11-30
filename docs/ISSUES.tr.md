# MARTOR — ilk on görev

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · **Türkçe** · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Bunları GitHub'da `scripts/create-issues.sh OWNER/REPO` ile oluşturun. Üstlenmek için bir konuya yorum yazın.

1. **`warc` ile `warcat` ve kendi yazıcıyı değerlendirin; kararı `docs/ADR-001.md` içine yazın** — `help wanted`, `docs`, `area:warc`
   Lisansları (yalnızca MIT ile uyumlu), API'yi, bakımı, kayıt başına gzip desteğini karşılaştırın. Her biriyle bir `response` kaydı prototipleyin.

2. **Tek bir HTTPS GET için WARC 1.1 request + response kayıtları yazın** — `help wanted`, `area:warc`
   `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI` alanlarını ekleyin. Bağımsız bir okuyucuyla yeniden okuyarak test edin.

3. **Ağaç içi SHA-256 ile `WARC-Payload-Digest` ve `WARC-Block-Digest`** — `good first issue`, `area:warc`
   `martor_core::sha256` kullanın; büyük gövdelerin belleğe sığması gerekmesin diye akış API'si (`update`/`finish`) ekleyin.

4. **Bir WACZ 1.1.1 paketleyin: `datapackage.json`, `pages.jsonl`, CDXJ dizini** — `help wanted`, `area:wacz`
   WARC için sıkıştırmasız zip. ReplayWeb.page'de açılmalıdır (nasıl denetlediğinizi belgeleyin).

5. **Yerel anahtarla WACZ-Auth imzalama (önce Ed25519)** — `help wanted`, `area:signing`
   Taslağa göre `datapackage-digest.json` üretin; taslaktan sapmaları kodda not edin.

6. **Yapılandırılabilir TSA URL'li RFC 3161 zaman damgası istemcisi** — `help wanted`, `area:tsa`
   İsteği oluşturun, yanıt belirtecini ayrıştırın, `.tsr` dosyasını arşivin yanında saklayın. Koda gömülü varsayılan TSA yok; birini nasıl seçeceğinizi belgeleyin.

7. **`martor verify FILE.wacz` — açık çıkış kodlarıyla çevrimdışı doğrulayıcı** — `help wanted`, `area:cli`
   0 = tüm denetimler geçti, 1 = kurcalanmış, 2 = desteklenmeyen/bozuk. Her denetimi yazdırın.

8. **Kurcalama test takımı: bir arşivin her dosyasında bir bayt çevirin** — `good first issue`, `tests`
   Testte örnek bir arşiv üretin, her bayt aralığını bir kez çevirin, `verify` işleminin başarısız olduğunu ve nerede olduğunu söylediğini doğrulayın.

9. **VERIGA'nın bağlantı çıkarma kurallarıyla sayfa alt kaynaklarını (CSS, resimler, srcset) yakalayın** — `help wanted`, `area:capture`
   VERIGA'nın çıkarıcısını (MIT) inceleyin ve kuralları taşıyın; robots.txt'ye varsayılan olarak uyun; nazik hız sınırları.

10. **JavaScript ağırlıklı sayfalar için DevTools protokolü üzerinden isteğe bağlı tarayıcı yakalama** — `help wanted`, `area:capture`
   Bir cargo özelliği arkasında; önce tasarım notu (hangi tarayıcı, ağ katmanı nasıl kaydedilir).
