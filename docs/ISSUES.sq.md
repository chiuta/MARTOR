# MARTOR — dhjetë detyrat e para

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · **Shqip** · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Krijoni ato në GitHub me `scripts/create-issues.sh OWNER/REPO`. Komentoni në një issue për ta marrë.

1. **Vlerësoni `warc` kundrejt `warcat` kundrejt shkruesit të vet; shkruani vendimin në `docs/ADR-001.md`** — `help wanted`, `docs`, `area:warc`
   Krahasoni licencat (vetëm të përputhshme me MIT), API-n, mirëmbajtjen, mbështetjen e gzip për çdo rekord. Prototipizoni një rekord `response` me secilin.

2. **Shkruani rekorde WARC 1.1 request + response për një GET të vetëm HTTPS** — `help wanted`, `area:warc`
   Përfshini `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`. Testoni duke e rilexuar me një lexues të pavarur.

3. **`WARC-Payload-Digest` dhe `WARC-Block-Digest` me SHA-256 brenda pemës** — `good first issue`, `area:warc`
   Përdorni `martor_core::sha256`; shtoni API streaming (`update`/`finish`) që trupat e mëdhenj të mos duhet të futen në memorie.

4. **Paketimi i një WACZ 1.1.1: `datapackage.json`, `pages.jsonl`, indeksi CDXJ** — `help wanted`, `area:wacz`
   Zip pa kompresim për WARC. Duhet të hapet në ReplayWeb.page (dokumentoni si e kontrolluat).

5. **Nënshkrimi WACZ-Auth me një çelës lokal (fillimisht Ed25519)** — `help wanted`, `area:signing`
   Prodhoni `datapackage-digest.json` sipas draftit; shënoni devijimet nga drafti në kod.

6. **Klient RFC 3161 timestamp me URL TSA të konfigurueshme** — `help wanted`, `area:tsa`
   Ndërtoni kërkesën, parsoni tokenin e përgjigjes, ruani `.tsr` pranë arkivit. Asnjë TSA e fiksuar si parazgjedhje; dokumentoni si zgjidhet një.

7. **`martor verify FILE.wacz` — verifikues offline me kode dalje të qarta** — `help wanted`, `area:cli`
   0 = të gjitha kontrollet kalojnë, 1 = i ndryshuar, 2 = i pambështetur/i gabuar. Printoni çdo kontroll.

8. **Paketa testesh për ndryshim: përmbysni një bajt në çdo skedar të një arkivi** — `good first issue`, `tests`
   Gjeneroni një arkiv shembull në test, përmbysni çdo diapazon bajtesh një herë, pohoni që `verify` dështon dhe thotë ku.

9. **Kapja e nënburimeve të faqes (CSS, imazhe, srcset) me rregullat e nxjerrjes së lidhjeve të VERIGA** — `help wanted`, `area:capture`
   Studioni nxjerrësin e VERIGA (MIT) dhe portoni rregullat; respektoni robots.txt si parazgjedhje; kufij të sjellshëm shpejtësie.

10. **Kapje opsionale me shfletues përmes protokollit DevTools për faqe të rënda me JavaScript** — `help wanted`, `area:capture`
   Pas një cargo feature; fillimisht shënim projektimi (cili shfletues, si regjistrohet shtresa e rrjetit).
