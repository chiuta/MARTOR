# MARTOR — Судово-технічне захоплення вебсторінок: WARC/WACZ із хешами, підписами та довіреними мітками часу, що перевіряються офлайн.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · **Українська** · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версія: 0.1.0-alpha.1 · Востаннє оновлено: 2026-11-22

🌐 https://martor.chiuta.ro

## Стан

Ранній каркас (пре-альфа): робочий простір збирається, а тести проходять у CI. Кожна запланована функція — відкрите завдання в `docs/issues/`.

## Запланований обсяг

- Записи запитів/відповідей WARC 1.1 для захоплення HTTPS із дайджестами вмісту та блоків (SHA-256).
- Пакування WACZ 1.1.1: `datapackage.json`, `pages.jsonl` та індекс CDXJ.
- Підпис локальним ключем Ed25519 (WACZ-Auth) і довірені мітки часу RFC 3161 від настроюваного TSA.
- `martor verify FILE.wacz`: офлайн-верифікатор із чіткими кодами завершення, підкріплений набором тестів на підробку.
- Захоплення підресурсів (CSS, зображення, srcset) і, за бажанням, захоплення через браузер за протоколом DevTools.

Нічого з цього ще не реалізовано: кожен пункт — відкрите завдання в `docs/issues/`.

## Збирання й тестування

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Долучитися

Прочитайте `CONTRIBUTING.md`, виберіть у `docs/issues/` завдання з міткою `good first issue` і відкрийте pull request. Жоден внесок не буває надто малим: рядок таблиці, тест чи переклад — усе враховується.

## Незалежна реалізація

Написано за публічними специфікаціями та підручниками; жодного стороннього вихідного коду не скопійовано (див. `CLEANROOM.md`).

## Ліцензія

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Підтримка

Trade-free: без стеження й реклами. Якщо застосунок корисний, ви можете підтримати автора: https://buymeacoffee.com/echo.of.the.strings
