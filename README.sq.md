# MARTOR — Kapje forenzike e uebit: WARC/WACZ me hashe, nënshkrime dhe vula kohore të besuara, e verifikueshme jashtë linje.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versioni: 0.1.0-alpha.1 · Përditësuar së fundi: 2026-11-22

🌐 https://martor.chiuta.ro

## Gjendja

Skelet i hershëm (para-alfa): hapësira e punës (workspace) ndërtohet dhe testet kalojnë në CI. Çdo veçori e planifikuar është një detyrë e hapur në `docs/issues/`.

## Fusha e planifikuar

- Regjistrime kërkesë/përgjigje WARC 1.1 për një kapje HTTPS, me përmbledhje (digest) të përmbajtjes dhe të bllokut (SHA-256).
- Paketimi WACZ 1.1.1: `datapackage.json`, `pages.jsonl` dhe një indeks CDXJ.
- Nënshkrim me një çelës lokal Ed25519 (WACZ-Auth) dhe vula kohore të besuara RFC 3161 nga një TSA i konfigurueshëm.
- `martor verify FILE.wacz`: verifikues jashtë linje me kode dalje të qarta, i mbështetur nga një grup testesh kundër ndryshimeve të paautorizuara.
- Kapja e nënburimeve (CSS, imazhe, srcset) dhe, opsionalisht, kapja përmes shfletuesit me protokollin DevTools.

Asnjë nga këto nuk është implementuar ende: çdo pikë është një detyrë e hapur në `docs/issues/`.

## Ndërtimi dhe testimi

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Kontribut

Lexoni `CONTRIBUTING.md`, zgjidhni një detyrë me etiketën `good first issue` nga `docs/issues/` dhe hapni një pull request. Asnjë kontribut nuk është shumë i vogël: llogaritet një rresht tabele, një test ose një përkthim.

## Implementim i pavarur

Shkruar nga specifikime publike dhe tekste shkollore; nuk kopjohet asnjë kod burimor i palëve të treta (shihni `CLEANROOM.md`).

## Licenca

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Mbështetje

Pa tregti (trade-free): pa gjurmim, pa reklama. Nëse ju vlen, mund ta mbështesni autorin: https://buymeacoffee.com/echo.of.the.strings
