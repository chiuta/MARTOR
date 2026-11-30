# MARTOR — первые десять задач

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · **Русский** · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Создайте их на GitHub командой `scripts/create-issues.sh OWNER/REPO`. Чтобы взять задачу, оставьте комментарий в задаче.

1. **Сравнить `warc`, `warcat` и собственный писатель; записать решение в `docs/ADR-001.md`** — `help wanted`, `docs`, `area:warc`
   Сравните лицензии (только совместимые с MIT), API, сопровождение, поддержку gzip для каждой записи. Сделайте прототип одной записи `response` с каждым вариантом.

2. **Записать записи WARC 1.1 request + response для одного запроса HTTPS GET** — `help wanted`, `area:warc`
   Включите `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`. Проверьте повторным чтением независимым читателем.

3. **`WARC-Payload-Digest` и `WARC-Block-Digest` с помощью встроенного SHA-256** — `good first issue`, `area:warc`
   Используйте `martor_core::sha256`; добавьте потоковый API (`update`/`finish`), чтобы большие тела не обязаны были помещаться в память.

4. **Упаковать WACZ 1.1.1: `datapackage.json`, `pages.jsonl`, индекс CDXJ** — `help wanted`, `area:wacz`
   Zip без сжатия для WARC. Должен открываться в ReplayWeb.page (опишите, как вы это проверили).

5. **Подпись WACZ-Auth локальным ключом (сначала Ed25519)** — `help wanted`, `area:signing`
   Создавайте `datapackage-digest.json` согласно черновику; отмечайте в коде отклонения от черновика.

6. **Клиент меток времени RFC 3161 с настраиваемым URL TSA** — `help wanted`, `area:tsa`
   Постройте запрос, разберите токен ответа, сохраните `.tsr` рядом с архивом. Никакого жёстко заданного TSA по умолчанию; опишите, как его выбрать.

7. **`martor verify FILE.wacz` — автономный верификатор с понятными кодами выхода** — `help wanted`, `area:cli`
   0 = все проверки пройдены, 1 = подделка, 2 = неподдерживаемый/некорректный. Выводите каждую проверку.

8. **Набор тестов на подделку: изменить один байт в каждом файле архива** — `good first issue`, `tests`
   Сгенерируйте образец архива в тесте, изменяйте каждый диапазон байтов по одному разу, проверяйте, что `verify` завершается ошибкой и указывает место.

9. **Захват вложенных ресурсов страницы (CSS, изображения, srcset) по правилам извлечения ссылок VERIGA** — `help wanted`, `area:capture`
   Изучите экстрактор VERIGA (MIT) и перенесите правила; по умолчанию соблюдайте robots.txt; вежливые ограничения частоты.

10. **Необязательный захват через браузер по протоколу DevTools для страниц с большим количеством JavaScript** — `help wanted`, `area:capture`
   За cargo-feature; сначала записка о проектировании (какой браузер, как записывать сетевой уровень).
