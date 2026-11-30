# MARTOR — Съдебно-технически (форензичен) архив на уеб страници: WARC/WACZ с хешове, подписи и доверени времеви печати, проверим офлайн.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · **Български** · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версия: 0.1.0-alpha.1 · Последна актуализация: 2026-11-22

🌐 https://martor.chiuta.ro

## Състояние

Ранен скелет (пре-алфа): работното пространство (workspace) се компилира и тестовете минават в CI. Всяка планирана функция е отворена задача в `docs/issues/`.

## Планиран обхват

- Записи на заявки и отговори WARC 1.1 за HTTPS заснемане, с контролни суми на съдържанието и блока (SHA-256).
- Пакетиране WACZ 1.1.1: `datapackage.json`, `pages.jsonl` и CDXJ индекс.
- Подписване с локален ключ Ed25519 (WACZ-Auth) и доверени времеви печати по RFC 3161 от конфигурируем TSA.
- `martor verify FILE.wacz`: офлайн проверка с ясни изходни кодове, подкрепена от набор тестове срещу подправяне.
- Заснемане на подресурси (CSS, изображения, srcset) и по желание заснемане през браузър чрез протокола DevTools.

Нищо от това още не е реализирано: всяка точка е отворена задача в `docs/issues/`.

## Компилиране и тестове

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Принос

Прочетете `CONTRIBUTING.md`, изберете задача с етикет `good first issue` от `docs/issues/` и отворете pull request. Никой принос не е твърде малък: ред в таблица, тест или превод също се броят.

## Независима реализация

Написано по публични спецификации и учебници; не е копиран чужд изходен код (вижте `CLEANROOM.md`).

## Лиценз

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подкрепа

Без търговия (trade-free): без проследяване, без реклами. Ако ви е полезно, можете да подкрепите автора: https://buymeacoffee.com/echo.of.the.strings
