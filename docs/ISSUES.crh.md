# MARTOR — ilk on vazife

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · **Qırımtatarca** · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Olarnı GitHub'da `scripts/create-issues.sh OWNER/REPO` ile yarat. Üstüne aluv içün issue'ğa yorum yaz.

1. **`warc`, `warcat` ve öz yazıcını ölçeştir; qararnı `docs/ADR-001.md` içine yaz** — `help wanted`, `docs`, `area:warc`
   Lisenziyalarnı (yalıñız MIT ile uyğunlarnı), API'ni, baqımnı, er kayıt başına gzip desteğini ölçeştir. Er biri ile bir `response` kaydını prototiple.

2. **Bir HTTPS GET içün WARC 1.1 request + response kayıtlarını yaz** — `help wanted`, `area:warc`
   `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI` qoş. Müstaqil oquyıcı ile tekrar oqup sına.

3. **`WARC-Payload-Digest` ve `WARC-Block-Digest` ağaç içindeki SHA-256 ile** — `good first issue`, `area:warc`
   `martor_core::sha256` qullan; büyük gövdeler yadğa sığmasın dep aqım API'si (`update`/`finish`) qoş.

4. **WACZ 1.1.1 paketle: `datapackage.json`, `pages.jsonl`, CDXJ indeksi** — `help wanted`, `area:wacz`
   WARC içün sıqıştırmasız zip. ReplayWeb.page'de açılmalı (nasıl tekşergeniñni hüjjetle).

5. **WACZ-Auth imzalaması yerli açar ile (evel Ed25519)** — `help wanted`, `area:signing`
   Taslaqqa köre `datapackage-digest.json` yarat; taslaqtan ayrılmalarnı kodda qayd et.

6. **Sazlanuvlı TSA URL'si ile RFC 3161 vaqıt damğası müşterisi** — `help wanted`, `area:tsa`
   Soruv yarat, cevap token'ini parse et, `.tsr` dosyesini arhiv yanında saqla. Qatı yazılğan TSA yoq; birini nasıl saylamaq kerekligini hüjjetle.

7. **`martor verify FILE.wacz` — açıq çıqış kodları bilen oflayn tekşerici** — `help wanted`, `area:cli`
   0 = barlıq tekşerüvler keçti, 1 = bozulğan, 2 = desteklenmegen/bozuq. Er tekşerüvni yazdır.

8. **Bozulma sınav toplamı: arhivniñ er dosyesinde bir baytnı almaştır** — `good first issue`, `tests`
   Sınavda nümune arhiv yarat, er bayt aralığını bir kere almaştır, `verify`'niñ muvaffaqiyetsiz olğanını ve nerede olğanını tasdıqla.

9. **Saife alt-resurslarını (CSS, resimler, srcset) VERIGA'nıñ bağlantı çıqarma qaideleri ile yaqala** — `help wanted`, `area:capture`
   VERIGA'nıñ çıqaruvcısını (MIT) öğren ve qaidelerni köçür; robots.txt'ni kökten hürmet et; nazik sürat çeklemeleri.

10. **JavaScript'li saifeler içün DevTools protokoli ile ihtiyariy brauzer yaqalavı** — `help wanted`, `area:capture`
   Cargo feature artında; evel dizayn notı (qaysı brauzer, tarmaq qatlamı nasıl yazılır).
