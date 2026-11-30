# MARTOR — pierwsze dziesięć zadań

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · **Polski** · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Utwórz je na GitHubie poleceniem `scripts/create-issues.sh OWNER/REPO`. Aby zająć zadanie, skomentuj zgłoszenie.

1. **Oceń `warc` vs `warcat` vs własny zapis; zapisz decyzję w `docs/ADR-001.md`** — `help wanted`, `docs`, `area:warc`
   Porównaj licencje (tylko zgodne z MIT), API, utrzymanie, obsługę gzip dla pojedynczych rekordów. Wykonaj prototyp jednego rekordu `response` każdym z nich.

2. **Zapisz rekordy WARC 1.1 request + response dla pojedynczego HTTPS GET** — `help wanted`, `area:warc`
   Uwzględnij `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`. Przetestuj, odczytując ponownie niezależnym czytnikiem.

3. **`WARC-Payload-Digest` i `WARC-Block-Digest` z wbudowanym SHA-256** — `good first issue`, `area:warc`
   Użyj `martor_core::sha256`; dodaj API strumieniowe (`update`/`finish`), aby duże treści nie musiały mieścić się w pamięci.

4. **Spakuj WACZ 1.1.1: `datapackage.json`, `pages.jsonl`, indeks CDXJ** — `help wanted`, `area:wacz`
   Zip bez kompresji dla WARC. Musi otwierać się w ReplayWeb.page (udokumentuj, jak to sprawdzono).

5. **Podpisywanie WACZ-Auth kluczem lokalnym (najpierw Ed25519)** — `help wanted`, `area:signing`
   Wygeneruj `datapackage-digest.json` zgodnie z szkicem; odstępstwa od szkicu odnotuj w kodzie.

6. **Klient znaczników czasu RFC 3161 z konfigurowalnym adresem URL TSA** — `help wanted`, `area:tsa`
   Zbuduj żądanie, sparsuj token odpowiedzi, zapisz `.tsr` obok archiwum. Bez domyślnego TSA wpisanego na stałe; udokumentuj, jak go wybrać.

7. **`martor verify FILE.wacz` — weryfikator offline z czytelnymi kodami wyjścia** — `help wanted`, `area:cli`
   0 = wszystkie kontrole przeszły, 1 = naruszony, 2 = nieobsługiwany/uszkodzony. Wypisuj każdą kontrolę.

8. **Zestaw testów manipulacji: odwróć jeden bajt w każdym pliku archiwum** — `good first issue`, `tests`
   Wygeneruj przykładowe archiwum w teście, odwróć każdy zakres bajtów raz, sprawdź, że `verify` zawodzi i wskazuje gdzie.

9. **Przechwytywanie podzasobów strony (CSS, obrazy, srcset) regułami ekstrakcji linków z VERIGA** — `help wanted`, `area:capture`
   Przeanalizuj ekstraktor VERIGA (MIT) i przenieś reguły; domyślnie respektuj robots.txt; grzeczne limity częstotliwości.

10. **Opcjonalne przechwytywanie przez przeglądarkę za pomocą protokołu DevTools dla stron mocno opartych na JavaScripcie** — `help wanted`, `area:capture`
   Za flagą funkcji cargo; najpierw notatka projektowa (która przeglądarka, jak rejestrować warstwę sieciową).
