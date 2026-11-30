# MARTOR — першых десец задачох

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · **Русиньскый язык** · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Створце їх на GitHub зоз `scripts/create-issues.sh OWNER/REPO`. Жебы сте задачу взали на себе, напишце коментар при нєй.

1. **Оцен `warc` напроцив `warcat` напроцив власного писаря; одлуку напиши до `docs/ADR-001.md`** — `help wanted`, `docs`, `area:warc`
   Порівнай ліцензиї (лєм компатибилни зоз MIT), API, одержованє, подперу gzip по записе. Прототипуй єден запис `response` зоз кажду.

2. **Пиши WARC 1.1 записи request + response за єден HTTPS GET** — `help wanted`, `area:warc`
   Включ `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`. Тестуй зоз новим читаньом независним читачом.

3. **`WARC-Payload-Digest` и `WARC-Block-Digest` зоз SHA-256 у дереве** — `good first issue`, `area:warc`
   Хасноц `martor_core::sha256`; додай streaming API (`update`/`finish`), так же велики цела не мушя влєсц до памети.

4. **Запакуй WACZ 1.1.1: `datapackage.json`, `pages.jsonl`, CDXJ індекс** — `help wanted`, `area:wacz`
   Zip без компресиї за WARC. Муші ше отворица у ReplayWeb.page (документуй, як сце то провери).

5. **WACZ-Auth подписованє зоз локалним ключом (найперше Ed25519)** — `help wanted`, `area:signing`
   Створ `datapackage-digest.json` по драфту; одступаня од драфту наведзце у кôду.

6. **RFC 3161 клієнт часового значку зоз конфіґурабилну URL TSA** — `help wanted`, `area:tsa`
   Збуд жадосц, парсуй токен одвита, складуй `.tsr` при архиви. Нїяка TSA не є твердо уписана; документуй, як єдну вибрац.

7. **`martor verify FILE.wacz` — офлайн провиртач зоз яснима ексит-кôдами** — `help wanted`, `area:cli`
   0 = вшитки провирки преходза, 1 = манипуловане, 2 = нєподпарте/похибне. Выпиши кажду провирку.

8. **Тест-сюїта за манипулацию: преверни єден байт у каждей датотеки архиву** — `good first issue`, `tests`
   Ґенеруй приклад архив у тесту, преверни кажди розпон байтох єдного раз, потвердз же `verify` паднє и гвари дзе.

9. **Хватай подресурси старонки (CSS, слики, srcset) зоз правилами екстракциї ліньків зоз VERIGA** — `help wanted`, `area:capture`
   Вивчи екстрактор VERIGA (MIT) и пренєшни правила; почитуй robots.txt по змоучаню; увидзни ліміти шпиши.

10. **Опцийне хватанє прегляднїком через DevTools протокол за старонки зоз вельо JavaScript** — `help wanted`, `area:capture`
   За cargo feature; найперше дизайн-нотата (хтори прегляднїк, як записовац мрежови слой).
