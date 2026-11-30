# MARTOR — prvih deset zadataka

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · **Hrvatski** · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Izradite ih na GitHubu pomoću `scripts/create-issues.sh OWNER/REPO`. Komentirajte issue da biste ga preuzeli.

1. **Procijeniti `warc` prema `warcat` prema vlastitom pisaču; odluku zapisati u `docs/ADR-001.md`** — `help wanted`, `docs`, `area:warc`
   Usporediti licence (samo one kompatibilne s MIT‑om), API, održavanje, podršku za gzip po zapisu. Prototipirati jedan `response` zapis sa svakim.

2. **Napisati WARC 1.1 zapise request + response za jedan HTTPS GET** — `help wanted`, `area:warc`
   Uključiti `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`. Testirati ponovnim čitanjem neovisnim čitačem.

3. **`WARC-Payload-Digest` i `WARC-Block-Digest` s ugrađenim SHA‑256** — `good first issue`, `area:warc`
   Koristiti `martor_core::sha256`; dodati streaming API (`update`/`finish`) kako veliki sadržaji ne bi morali stati u memoriju.

4. **Spakirati WACZ 1.1.1: `datapackage.json`, `pages.jsonl`, CDXJ indeks** — `help wanted`, `area:wacz`
   Zip bez kompresije za WARC. Mora se otvoriti u ReplayWeb.page (dokumentirati kako ste provjerili).

5. **WACZ‑Auth potpisivanje lokalnim ključem (prvo Ed25519)** — `help wanted`, `area:signing`
   Proizvesti `datapackage-digest.json` prema nacrtu; odstupanja od nacrta zabilježiti u kôdu.

6. **RFC 3161 klijent vremenskog žiga s podesivim TSA URL‑om** — `help wanted`, `area:tsa`
   Izgraditi zahtjev, parsirati token odgovora, pohraniti `.tsr` pokraj arhive. Nijedan zadani TSA nije ugrađen u kôd; dokumentirati kako ga odabrati.

7. **`martor verify FILE.wacz` — izvanmrežni verifikator s jasnim izlaznim kodovima** — `help wanted`, `area:cli`
   0 = sve provjere prolaze, 1 = neovlašteno mijenjano, 2 = nepodržano/neispravno. Ispisati svaku provjeru.

8. **Paket testova neovlaštenih izmjena: promijeniti jedan bajt u svakoj datoteci arhive** — `good first issue`, `tests`
   Generirati uzorak arhive u testu, promijeniti svaki raspon bajtova jednom, provjeriti da `verify` pada i kaže gdje.

9. **Hvatati podresurse stranice (CSS, slike, srcset) pravilima VERIGA‑ina izdvajanja poveznica** — `help wanted`, `area:capture`
   Proučiti VERIGA‑in ekstraktor (MIT) i prenijeti pravila; poštovati robots.txt zadano; pristojna ograničenja brzine.

10. **Neobvezno hvatanje preglednikom preko DevTools protokola za stranice bogate JavaScriptom** — `help wanted`, `area:capture`
   Iza cargo featurea; prvo bilješka o dizajnu (koji preglednik, kako snimiti mrežni sloj).
