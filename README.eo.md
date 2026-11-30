# MARTOR — Krimmedicina (forensa) kaptado de retpaĝoj: WARC/WACZ kun haŝoj, subskriboj kaj fidindaj tempomarkoj, kontrolebla senrete.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md)

Versio: 0.1.0-alpha.1 · Laste ĝisdatigita: 2026-11-22

🌐 https://martor.chiuta.ro

## Stato

Frua skeleto (antaŭ-alfa): la laborspaco (workspace) konstruiĝas kaj la testoj sukcesas en CI. Ĉiu planita funkcio estas malferma tasko en `docs/issues/`.

## Planita amplekso

- WARC 1.1 petaj/respondaj rikordoj por HTTPS-kaptado, kun ŝarĝaj kaj blokaj kontrolsumoj (SHA-256).
- WACZ 1.1.1 pakado: `datapackage.json`, `pages.jsonl` kaj CDXJ-indekso.
- Subskribo per loka Ed25519-ŝlosilo (WACZ-Auth) kaj fidindaj tempomarkoj laŭ RFC 3161 de agordebla TSA.
- `martor verify FILE.wacz`: senreta kontrolilo kun klaraj elirkodoj, subtenata de testaro kontraŭ malice ŝanĝita enhavo.
- Kaptado de subrimedoj (CSS, bildoj, srcset) kaj, laŭvole, kaptado per retumilo tra la protokolo DevTools.

Nenio el ĉi tio estas ankoraŭ realigita: ĉiu punkto estas malferma tasko en `docs/issues/`.

## Konstruado kaj testado

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Kontribuo

Legu `CONTRIBUTING.md`, elektu taskon markitan per `good first issue` el `docs/issues/` kaj malfermu pull request. Neniu kontribuo estas tro malgranda: kalkulas tabellinio, testo aŭ traduko.

## Sendependa realigo

Verkita laŭ publikaj specifoj kaj lernolibroj; neniu fontkodo de triaj partioj estas kopiita (vidu `CLEANROOM.md`).

## Licenco

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Subteno

Sen komerco (trade-free): sen spurado, sen reklamoj. Se ĝi utilas al vi, vi povas subteni la aŭtoron: https://buymeacoffee.com/echo.of.the.strings
