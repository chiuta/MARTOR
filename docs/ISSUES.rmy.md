# MARTOR — e angluna deš buti

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · **Romani čhib** · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Kera len ko GitHub le `scripts/create-issues.sh OWNER/REPO`. Pišin jekh komentar ko issue te phenes kaj lea les.

1. **Evaluin `warc` vs `warcat` vs korkoro writer; pišin o hotarisaripe ando `docs/ADR-001.md`** — `help wanted`, `docs`, `area:warc`
   Komparin e licenci (samo MIT-kompatibile), API, mentenansa, gzip per-record support. Kerel prototipo jekh `response` record le sakones.

2. **Pišin WARC 1.1 request + response records vaś jekh HTTPS GET** — `help wanted`, `area:warc`
   Thov `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`. Testin le citipe palpale le jekh nezavisno reader.

3. **`WARC-Payload-Digest` thaj `WARC-Block-Digest` le SHA-256 ando tree** — `good first issue`, `area:warc`
   Isteminen `martor_core::sha256`; thov streaming API (`update`/`finish`) te na trebul le bare body-urjen te si ande memorija.

4. **Pachetin jekh WACZ 1.1.1: `datapackage.json`, `pages.jsonl`, CDXJ index** — `help wanted`, `area:wacz`
   Zip bi compresija vaś o WARC. Trebul te ušťarel pes ando ReplayWeb.page (dokumentin sar kontrolisardan).

5. **WACZ-Auth signing le lokalo kheja (Ed25519 majanglal)** — `help wanted`, `area:signing`
   Kerel `datapackage-digest.json` pala o draft; phen e diferencije katar o draft ando kod.

6. **RFC 3161 timestamp client le konfigurabilo TSA URL** — `help wanted`, `area:tsa`
   Ker o request, parsin o response token, ikerel o `.tsr` paše o archive. Nane TSA hard-coded; dokumentin sar te alaves jekh.

7. **`martor verify FILE.wacz` — offline verifier le sikade exit code-urjenca** — `help wanted`, `area:cli`
   0 = sa kontrolurja nakhen, 1 = paruvdo, 2 = na supportuime/phagardo. Printin sako kontrolo.

8. **Tamper test-suite: paruv jekh byte ande sako file le archiveskoro** — `good first issue`, `tests`
   Kera jekh sample archive ando test, paruv sako byte range jekh drom, asertin kaj `verify` na nakhel thaj phenel kaj.

9. **Capture page sub-resources (CSS, images, srcset) le VERIGA link extraction rules** — `help wanted`, `area:capture`
   Dikh o extractor le VERIGA-ko (MIT) thaj porti e rules; pačiv robots.txt default; politikano rate limits.

10. **Opcionalno browser capture ke DevTools protokolo vaś e JavaScript-bare pagine** — `help wanted`, `area:capture`
   Pala jekh cargo feature; design note angleder (savo browser, sar te inkel o network layer).
