# MARTOR — Forensiko lipsimo le vebosqo: WARC/WACZ le hasha, le semnaturi thaj le patyavale mothovde vremesqe, so shaj te dikhel pe bi internet.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versia: 0.1.0-alpha.1 · Palutni nevidipen: 2026-11-22

🌐 https://martor.chiuta.ro

## Stari

Skeleto ankle (pre-alfa): o workspace bichol thaj le testuri nikon ando CI. Sa so si planuimè si putardi buti ando `docs/issues/`.

## Planuimo ohvato

- Ramosarimata WARC 1.1 vaš mangipen/pharuvipen vaš jekh lipsimo HTTPS, le digesturi le payload thaj le blokosqe (SHA-256).
- Paketisaripen WACZ 1.1.1: `datapackage.json`, `pages.jsonl` thaj jekh indeksi CDXJ.
- Semnaripen jekhe lokalone chavesqa Ed25519 (WACZ-Auth) thaj patyavale mothovde vremesqe RFC 3161 katar jekh TSA so shaj te keren les.
- `martor verify FILE.wacz`: verifikatori bi internet le sikade kodura anglo-avrital, thodo pe jekh sumnalo kotor testurengo vaš falsifikarimata.
- Lipsimo le suboserengo (CSS, imaji, srcset) thaj, te kamel pe, lipsimo le browseresa pe o protokolo DevTools.

Ni jekh katar kadava ni si ankoni keda: sa so si jekh putardi buti ando `docs/issues/`.

## Keripen thaj testuri

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Del godi

Genen o `CONTRIBUTING.md`, lel jekh buti le etiketaha `good first issue` andar o `docs/issues/` thaj putren jekh pull request. Nisavi del godi ni si but cini: jekh rindo andar tabela, jekh test vaj jekh targumi si but.

## Nezavisno keripen

Ramome pal le publichne specifikacie thaj le kechaja; ni jekh kod anglo dujto nashti kopirimo (dikh `CLEANROOM.md`).

## Licenca

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Zorali

Trade-free: bi dikhimasqo, bi reklamengo. Te si tuke xasnisardo, shaj zoralis le autorose: https://buymeacoffee.com/echo.of.the.strings
