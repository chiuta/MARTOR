# MARTOR — Captura interretialis forensica: WARC/WACZ cum hashibus, subscriptionibus et signis temporis fidis, extra rete verificabilis.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · **Latina**

Versio: 0.1.0-alpha.1 · Ultimo renovatum: 2026-11-22

🌐 https://martor.chiuta.ro

## Status

Primum schema (ante-alpha): spatium operis (workspace) aedificatur et probationes in CI transeunt. Omnis functio destinata est munus apertum in `docs/issues/`.

## Ambitus destinatus

- Tabulae rogationum et responsorum WARC 1.1 pro captura HTTPS, cum compendiis (digests) contenti et blocci (SHA-256).
- Fasciculatio WACZ 1.1.1: `datapackage.json`, `pages.jsonl` et index CDXJ.
- Subscriptio clave locali Ed25519 (WACZ-Auth) et signa temporis fida RFC 3161 a TSA configurabili.
- `martor verify FILE.wacz`: verificator extra rete cum codicibus exitus claris, probationibus contra violationem munitus.
- Captura subresourcium (CSS, imagines, srcset) et, si libet, captura per navigatrum protocollo DevTools.

Nihil horum adhuc effectum est: omnis res est munus apertum in `docs/issues/`.

## Aedificatio et probatio

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Contributio

Lege `CONTRIBUTING.md`, elige munus titulo `good first issue` notatum ex `docs/issues/` et aperi pull request. Nulla contributio nimis parva est: versus tabulae, probatio vel translatio numeratur.

## Effectio independens

Ex publicis specificationibus et libris scholasticis scripta; nullus fons tertiorum exscribitur (vide `CLEANROOM.md`).

## Licentia

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Auxilium

Sine mercatura (trade-free): sine vestigatione, sine publicitate. Si tibi utile est, auctorem iuvare potes: https://buymeacoffee.com/echo.of.the.strings
