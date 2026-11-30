# MARTOR — Форензичко хватање веба: WARC/WACZ са хешевима, потписима и поузданим временским жиговима, проверљив ван мреже.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · **Српски** · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзија: 0.1.0-alpha.1 · Последње ажурирање: 2026-11-22

🌐 https://martor.chiuta.ro

## Стање

Рани костур (пре-алфа): радни простор се гради, а тестови пролазе у CI-ју. Свака планирана функција је отворен задатак у `docs/issues/`.

## Планирани обим

- WARC 1.1 записи захтева/одговора за HTTPS хватање, са сажецима садржаја и блокова (SHA-256).
- WACZ 1.1.1 паковање: `datapackage.json`, `pages.jsonl` и CDXJ индекс.
- Потписивање локалним Ed25519 кључем (WACZ-Auth) и поуздани временски жигови RFC 3161 са подесивог TSA.
- `martor verify FILE.wacz`: верификатор ван мреже са јасним излазним кодовима, подржан скупом тестова за фалсификовање.
- Хватање подресурса (CSS, слике, srcset) и, по жељи, хватање прегледачем преко DevTools протокола.

Ништа од тога још није имплементирано: свака ставка је отворен задатак у `docs/issues/`.

## Грађење и тестирање

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Допринос

Прочитајте `CONTRIBUTING.md`, изаберите у `docs/issues/` задатак са ознаком `good first issue` и отворите pull request. Ниједан допринос није премали: ред табеле, тест или превод — све се рачуна.

## Независна имплементација

Написано на основу јавних спецификација и уџбеника; ниједан изворни код трећих страна није копиран (погледајте `CLEANROOM.md`).

## Лиценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подршка

Trade-free: без праћења и без реклама. Ако вам је корисно, можете подржати аутора: https://buymeacoffee.com/echo.of.the.strings
