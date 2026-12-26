# MARTOR — Forensic web capture: WARC/WACZ with hashes, signatures and trusted timestamps, verifiable offline.

**English** · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

> **Pre-alpha, not implemented.** The title above describes the *goal*, not the current state. Today the only working command is `martor sha256 FILE`. Capture, WARC/WACZ, signing, timestamps and `martor verify` do not exist yet. Do not use MARTOR for evidence.

Version: 0.1.0-alpha.2 · Last updated: 2026-12-26

🌐 https://martor.chiuta.ro

## Status

Early skeleton (pre-alpha): the workspace builds and the tests pass in CI. Every planned feature is an open task in `docs/issues/`.

## Planned scope

- WARC 1.1 request/response records for an HTTPS capture, with payload and block digests (SHA-256).
- WACZ 1.1.1 packaging: `datapackage.json`, `pages.jsonl` and a CDXJ index.
- Signing with a local Ed25519 key (WACZ-Auth) and RFC 3161 trusted timestamps from a configurable TSA.
- `martor verify FILE.wacz`: offline verifier with clear exit codes, backed by a tamper test-suite.
- Sub-resource capture (CSS, images, srcset) and, optionally, browser capture over the DevTools protocol.

None of this is implemented yet: each item is an open task in `docs/issues/`.

## Build and test

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

`martor check-update` asks `api.github.com` whether a newer version exists. It runs only when you type it, downloads and installs nothing, and uses the system `curl`; GitHub sees your IP address.

## Contribute

Read `CONTRIBUTING.md`, pick a task labelled `good first issue` from `docs/issues/` and open a pull request. No contribution is too small: a table row, a test or a translation counts.

## Independent implementation

Written from public specifications and textbooks; no third-party source code is copied (see `CLEANROOM.md`).

## License

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Support

Trade-free: no tracking, no ads. If it is useful, you can support the author: https://buymeacoffee.com/echo.of.the.strings

## Calitate și securitate

Verificări rulate local (18 dec. 2026):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings și cargo test --workspace: ok (toolchain stable 1.97.0).
- `cargo audit`: rulat la 18 dec. 2026, fără vulnerabilități și fără avertismente (detalii în secțiunea „Audit dependențe” de mai jos); dependențele sunt urmărite în continuare și prin Dependabot.
- Pagina web (`index.html`): scoruri Lighthouse 12.8.2 măsurate la 18 dec. 2026 pe un server local, fără compresie, cu emulare mobilă și rețea 4G încetinită: performanță 97, accesibilitate 100, bune practici 100, SEO 92. Dialogul „Calitate și securitate” se deschide cu `index.html?calitate` sau `#calitate` și arată aceste scoruri împreună cu verificări făcute chiar în browserul tău.
- Raportarea vulnerabilităților: vezi [SECURITY.md](SECURITY.md) (alexio@trom.tf).

## Audit dependențe

Rezultatul real al rulării din 18 dec. 2026 (21:51 UTC):

- Comandă: `cargo audit -f Cargo.lock` (toolchain stable 1.97.0), cu cargo-audit 0.23.0.
- Baza de advisory-uri: [RustSec advisory-db](https://github.com/RustSec/advisory-db), descărcată la rulare: 1662 de advisory-uri, commit `d1dd20e` din 18 dec. 2026 (11:52, +01:00). Niciun advisory ignorat.
- Rezultat: **0 vulnerabilități, 0 avertismente** (cod de ieșire 0).
- Ce acoperă: `Cargo.lock` are 2 crate-uri, ambele ale proiectului (`martor-core` și `martor-cli`). MARTOR nu are deocamdată dependențe externe, deci nu a fost nimic de actualizat. Un audit curat înseamnă doar că nicio intrare din baza RustSec nu se aplică la data rulării; nu este o garanție de securitate.
- Reluare: `cargo audit -f Cargo.lock`, după fiecare schimbare a dependențelor.
