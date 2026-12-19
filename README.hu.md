# MARTOR — Bizonyító erejű webes rögzítés: WARC/WACZ hash-ekkel, aláírásokkal és megbízható időbélyeggel, offline ellenőrizhető.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · **Magyar**

> **Pre-alfa, nincs megvalósítva.** A fenti cím a *célt* írja le, nem a jelenlegi állapotot. Ma csak a `martor sha256 FÁJL` parancs működik. A rögzítés, WARC/WACZ, aláírás, időbélyeg és a `martor verify` még nem létezik. Ne használja a MARTOR-t bizonyítékként.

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

<!-- fff:quality:start -->
## Minőség és biztonság

**Lighthouse** (2026-12-18; v12.8.2; mobil emuláció, tömörítés nélküli helyi szerver): teljesítmény 97 · akadálymentesség 100 · ajánlott eljárások 100 · SEO 92.

A pontszámokat tömörítés nélküli helyi szerveren mértük; más szervereken az eredmények eltérhetnek.

**Élő minőségoldal:** adja hozzá az oldal címéhez a `?calitate` részt (vagy utána a `#calitate` részt), hogy lássa a pontszámgyűrűket, a saját böngészőjében mért teljesítményellenőrzéseket és a biztonsági ellenőrzéseket (HTTPS, Content-Security-Policy, sütik, harmadik felek szerverei és más).

- **Content-Security-Policy:** az oldal szigorú szabályzatot deklarál a szkriptekre, amely sem az `unsafe-inline`, sem az `unsafe-eval` használatát nem engedi.
- **Nincs deklarált külső kapcsolat:** az oldal nem deklarál kimenő szervereket (egress: none).
- **Sebezhetőségek jelentése:** lásd a `SECURITY.md` fájlt.
- **Függőségfrissítések:** a Dependabot be van kapcsolva (`.github/dependabot.yml`).

A legutóbbi ellenőrzések (formázás, linting, tesztek, függőségi audit) részletei a fő README-ben találhatók.
<!-- fff:quality:end -->

## Licenc

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Támogatás

Trade-free: nincs követés, nincs reklám. Ha hasznos számodra, támogathatod a szerzőt: https://buymeacoffee.com/echo.of.the.strings
