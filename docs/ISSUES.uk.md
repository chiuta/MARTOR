# MARTOR — перші десять завдань

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · **Українська** · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Створіть їх на GitHub за допомогою `scripts/create-issues.sh OWNER/REPO`. Щоб узяти завдання, залиште коментар до issue.

1. **Оцінити `warc` проти `warcat` проти власного записувача; записати рішення в `docs/ADR-001.md`** — `help wanted`, `docs`, `area:warc`
   Порівняйте ліцензії (лише сумісні з MIT), API, підтримку, підтримку gzip на рівні запису. Зробіть прототип одного запису `response` кожним із них.

2. **Записати WARC 1.1 записи request + response для одного HTTPS GET** — `help wanted`, `area:warc`
   Включіть `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`. Перевірте повторним читанням незалежним читачем.

3. **`WARC-Payload-Digest` і `WARC-Block-Digest` із вбудованим SHA-256** — `good first issue`, `area:warc`
   Використовуйте `martor_core::sha256`; додайте потоковий API (`update`/`finish`), щоб великі тіла не мусили вміщатися в пам'ять.

4. **Пакування WACZ 1.1.1: `datapackage.json`, `pages.jsonl`, індекс CDXJ** — `help wanted`, `area:wacz`
   Zip без стиснення для WARC. Має відкриватися в ReplayWeb.page (задокументуйте, як ви це перевірили).

5. **Підписування WACZ-Auth локальним ключем (спершу Ed25519)** — `help wanted`, `area:signing`
   Створюйте `datapackage-digest.json` згідно з чернеткою; відхилення від чернетки відзначайте в коді.

6. **Клієнт позначок часу RFC 3161 із конфігурованим URL TSA** — `help wanted`, `area:tsa`
   Побудуйте запит, розберіть токен відповіді, зберігайте `.tsr` поруч з архівом. Жодного TSA, жорстко закодованого за замовчуванням; задокументуйте, як його вибрати.

7. **`martor verify FILE.wacz` — офлайн-верифікатор з чіткими кодами виходу** — `help wanted`, `area:cli`
   0 = усі перевірки пройдено, 1 = пошкоджено, 2 = непідтримуваний/некоректний. Виводьте кожну перевірку.

8. **Набір тестів на підробку: змінити один байт у кожному файлі архіву** — `good first issue`, `tests`
   Згенеруйте зразковий архів у тесті, змініть кожен діапазон байтів по одному разу, перевірте, що `verify` завершується невдачею й каже де.

9. **Захоплення підресурсів сторінки (CSS, зображення, srcset) за правилами добування посилань VERIGA** — `help wanted`, `area:capture`
   Вивчіть екстрактор VERIGA (MIT) і перенесіть правила; типово поважайте robots.txt; ввічливі обмеження частоти.

10. **Необов'язкове захоплення браузером через протокол DevTools для сторінок, насичених JavaScript** — `help wanted`, `area:capture`
   За cargo feature; спершу нотатка про дизайн (який браузер, як записувати мережевий рівень).
