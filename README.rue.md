# MARTOR — Форензично схопйованє веба: WARC/WACZ з гешами, подписами и довереними часовима печатками, проверююце офлайн.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · **Русиньскый язык** · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзия: 0.1.0-alpha.1 · Остатня актуализация: 2026-11-22

🌐 https://martor.chiuta.ro

## Статус

Рани скелет (пре-алфа): роботни простор (workspace) ше будує и тести у CI преходза. Кажда планована функция є отворени задаток у `docs/issues/`.

## Планована обсяг

- Записи жадань и одвитох WARC 1.1 за HTTPS схопйованє, з контролнима сумами обсягу и блоку (SHA-256).
- Пакованє WACZ 1.1.1: `datapackage.json`, `pages.jsonl` и индекс CDXJ.
- Подписованє локалним ключом Ed25519 (WACZ-Auth) и доверени часови печатки RFC 3161 з настановлїветого TSA.
- `martor verify FILE.wacz`: офлайн проверйовач з ясними кодами виходу, подпарти зоставом тестох проти фалшованя.
- Схопйованє подресурсох (CSS, образи, srcset) и, по жеданю, схопйованє през прегляднїк по протоколу DevTools.

Нич з того ище нє реализоване: кажда точка є отворени задаток у `docs/issues/`.

## Будованє и тестованє

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Участь

Прочитайце `CONTRIBUTING.md`, виберице задаток з означеньом `good first issue` з `docs/issues/` и отвориц pull request. Никаки приспевок нє є премали: ряд табелї, тест або превод тиж ше числи.

## Независна реализация

Написане по явних спецификацийох и учебнїкох; нїяки зводни код третих особох нє ше копирує (позрице `CLEANROOM.md`).

## Лиценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подпера

Без торговини (trade-free): без праценя, без реклами. Єли вам є то хасновите, можеце подперц автора: https://buymeacoffee.com/echo.of.the.strings
