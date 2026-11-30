# MARTOR — Bizonyító erejű webes rögzítés: WARC/WACZ hash-ekkel, aláírásokkal és megbízható időbélyeggel, offline ellenőrizhető.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · **Magyar** · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verzió: 0.1.0-alpha.1 · Utolsó frissítés: 2026-11-22

🌐 https://martor.chiuta.ro

## Állapot

Korai váz (pre-alfa): a workspace lefordul, a tesztek a CI-ben lefutnak. Minden tervezett funkció nyitott feladat a `docs/issues/` mappában.

## Tervezett terjedelem

- WARC 1.1 kérés/válasz rekordok HTTPS-rögzítéshez, adatrész- és blokk-kivonatokkal (SHA-256).
- WACZ 1.1.1 csomagolás: `datapackage.json`, `pages.jsonl` és CDXJ-index.
- Aláírás helyi Ed25519 kulccsal (WACZ-Auth) és megbízható RFC 3161 időbélyeg beállítható TSA-tól.
- `martor verify FILE.wacz`: offline ellenőrző egyértelmű kilépési kódokkal, módosításvizsgáló tesztcsomaggal.
- Alerőforrások (CSS, képek, srcset) rögzítése és opcionálisan böngészős rögzítés a DevTools protokollal.

Ezek közül még semmi sincs megvalósítva: minden pont nyitott feladat a `docs/issues/` mappában.

## Fordítás és tesztelés

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Közreműködés

Olvasd el a `CONTRIBUTING.md` fájlt, válassz egy `good first issue` címkéjű feladatot a `docs/issues/` mappából, és nyiss pull requestet. Nincs túl kicsi hozzájárulás: egy táblázatsor, egy teszt vagy egy fordítás is számít.

## Független megvalósítás

Nyilvános specifikációk és tankönyvek alapján íródott; harmadik fél forráskódját nem másoltuk (lásd `CLEANROOM.md`).

## Licenc

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Támogatás

Trade-free: nincs követés, nincs reklám. Ha hasznos számodra, támogathatod a szerzőt: https://buymeacoffee.com/echo.of.the.strings
