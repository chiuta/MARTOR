# MARTOR — първите десет задачи

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · **Български** · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Създайте ги в GitHub с `scripts/create-issues.sh OWNER/REPO`. Коментирайте задача, за да я поемете.

1. **Оценка на `warc` срещу `warcat` срещу собствен записвач; запишете решението в `docs/ADR-001.md`** — `help wanted`, `docs`, `area:warc`
   Сравнете лицензите (само съвместими с MIT), API, поддръжката, поддръжката на gzip за всеки запис. Направете прототип на един запис `response` с всеки.

2. **Запис на WARC 1.1 записи request + response за един HTTPS GET** — `help wanted`, `area:warc`
   Включете `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`. Тествайте чрез повторно четене с независим четец.

3. **`WARC-Payload-Digest` и `WARC-Block-Digest` с вградения SHA-256** — `good first issue`, `area:warc`
   Използвайте `martor_core::sha256`; добавете поточен API (`update`/`finish`), за да не е нужно големите тела да се побират в паметта.

4. **Пакетиране на WACZ 1.1.1: `datapackage.json`, `pages.jsonl`, CDXJ индекс** — `help wanted`, `area:wacz`
   Zip без компресия за WARC. Трябва да се отваря в ReplayWeb.page (документирайте как сте проверили).

5. **Подписване WACZ-Auth с локален ключ (първо Ed25519)** — `help wanted`, `area:signing`
   Създайте `datapackage-digest.json` според чернова; отбележете отклоненията от черновата в кода.

6. **Клиент за времеви печат по RFC 3161 с настройваем URL на TSA** — `help wanted`, `area:tsa`
   Изградете заявката, разчетете токена в отговора, запазете `.tsr` до архива. Без твърдо зададена TSA по подразбиране; документирайте как се избира.

7. **`martor verify FILE.wacz` — офлайн верификатор с ясни изходни кодове** — `help wanted`, `area:cli`
   0 = всички проверки минават, 1 = подправен, 2 = неподдържан/повреден. Отпечатвайте всяка проверка.

8. **Тестов набор за подправяне: обръщане на един байт във всеки файл на архива** — `good first issue`, `tests`
   Генерирайте примерен архив в теста, обърнете всеки байтов диапазон по веднъж, потвърдете, че `verify` се проваля и казва къде.

9. **Улавяне на подресурсите на страницата (CSS, изображения, srcset) с правилата на VERIGA за извличане на връзки** — `help wanted`, `area:capture`
   Проучете извличането във VERIGA (MIT) и пренесете правилата; по подразбиране спазвайте robots.txt; учтиви ограничения на честотата.

10. **Незадължително улавяне през браузър чрез протокола DevTools за страници с много JavaScript** — `help wanted`, `area:capture`
   Зад cargo feature; първо бележка за дизайна (кой браузър, как да се записва мрежовият слой).
