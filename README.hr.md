# MARTOR — Forenzičko arhiviranje weba: WARC/WACZ s hash vrijednostima, potpisima i pouzdanim vremenskim žigovima, provjerljivo izvan mreže.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · **Hrvatski** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verzija: 0.1.0-alpha.1 · Zadnje ažurirano: 2026-11-22

🌐 https://martor.chiuta.ro

## Stanje

Rani kostur (pre-alfa): radni prostor (workspace) se gradi, a testovi prolaze u CI-ju. Svaka planirana značajka otvoreni je zadatak u `docs/issues/`.

## Planirani opseg

- WARC 1.1 zapisi zahtjeva i odgovora za HTTPS snimanje, s kontrolnim sažecima sadržaja i bloka (SHA-256).
- WACZ 1.1.1 pakiranje: `datapackage.json`, `pages.jsonl` i CDXJ indeks.
- Potpisivanje lokalnim ključem Ed25519 (WACZ-Auth) i pouzdani vremenski žigovi RFC 3161 iz podesivog TSA-a.
- `martor verify FILE.wacz`: provjera izvan mreže s jasnim izlaznim kodovima, potkrijepljena skupom testova protiv krivotvorenja.
- Snimanje podresursa (CSS, slike, srcset) i, po želji, snimanje preglednikom preko protokola DevTools.

Ništa od ovoga još nije implementirano: svaka stavka otvoreni je zadatak u `docs/issues/`.

## Izgradnja i testiranje

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Doprinos

Pročitajte `CONTRIBUTING.md`, odaberite zadatak s oznakom `good first issue` iz `docs/issues/` i otvorite pull request. Nijedan doprinos nije premalen: redak tablice, test ili prijevod se računa.

## Neovisna implementacija

Napisano prema javnim specifikacijama i udžbenicima; ne kopira se nikakav izvorni kod trećih strana (vidi `CLEANROOM.md`).

## Licencija

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podrška

Bez trgovine (trade-free): bez praćenja, bez oglasa. Ako vam je korisno, možete podržati autora: https://buymeacoffee.com/echo.of.the.strings
