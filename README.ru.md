# MARTOR — Криминалистический захват веб-страниц: WARC/WACZ с хешами, подписями и доверенными метками времени, проверяемый офлайн.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · **Русский** · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версия: 0.1.0-alpha.1 · Последнее обновление: 2026-11-22

🌐 https://martor.chiuta.ro

## Состояние

Ранний каркас (пре-альфа): рабочее пространство собирается, а тесты проходят в CI. Каждая запланированная функция — открытая задача в `docs/issues/`.

## Планируемый объём

- Записи запросов/ответов WARC 1.1 для захвата HTTPS с дайджестами содержимого и блоков (SHA-256).
- Упаковка WACZ 1.1.1: `datapackage.json`, `pages.jsonl` и индекс CDXJ.
- Подпись локальным ключом Ed25519 (WACZ-Auth) и доверенные метки времени RFC 3161 от настраиваемого TSA.
- `martor verify FILE.wacz`: офлайн-верификатор с чёткими кодами завершения, подкреплённый набором тестов на подделку.
- Захват подресурсов (CSS, изображения, srcset) и, по желанию, захват через браузер по протоколу DevTools.

Ничего из этого ещё не реализовано: каждый пункт — открытая задача в `docs/issues/`.

## Сборка и тестирование

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Как внести вклад

Прочитайте `CONTRIBUTING.md`, выберите в `docs/issues/` задачу с меткой `good first issue` и откройте pull request. Любой вклад важен: строка таблицы, тест или перевод — всё засчитывается.

## Независимая реализация

Написано по открытым спецификациям и учебникам; сторонний исходный код не копировался (см. `CLEANROOM.md`).

## Лицензия

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Поддержка

Trade-free: без слежки и рекламы. Если приложение полезно, вы можете поддержать автора: https://buymeacoffee.com/echo.of.the.strings
