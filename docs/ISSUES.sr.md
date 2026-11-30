# MARTOR — првих десет задатака

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · **Српски** · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Направите их на GitHub-у помоћу `scripts/create-issues.sh OWNER/REPO`. Оставите коментар на issue-у да бисте га преузели.

1. **Проценити `warc` наспрам `warcat` наспрам сопственог писца; одлуку записати у `docs/ADR-001.md`** — `help wanted`, `docs`, `area:warc`
   Упоредите лиценце (само компатибилне са MIT), API, одржавање, подршку за gzip по запису. Направите прототип једног `response` записа са сваким.

2. **Написати WARC 1.1 request + response записе за један HTTPS GET** — `help wanted`, `area:warc`
   Укључите `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`. Тестирајте поновним читањем независним читачем.

3. **`WARC-Payload-Digest` и `WARC-Block-Digest` помоћу SHA-256 из стабла** — `good first issue`, `area:warc`
   Користите `martor_core::sha256`; додајте API за стриминг (`update`/`finish`) да велика тела не морају стати у меморију.

4. **Паковање WACZ 1.1.1: `datapackage.json`, `pages.jsonl`, CDXJ индекс** — `help wanted`, `area:wacz`
   Zip без компресије за WARC. Мора се отварати у ReplayWeb.page (документујте како сте проверили).

5. **WACZ-Auth потписивање локалним кључем (прво Ed25519)** — `help wanted`, `area:signing`
   Направите `datapackage-digest.json` према нацрту; одступања од нацрта забележите у коду.

6. **RFC 3161 клијент за временски жиг са подесивим TSA URL-ом** — `help wanted`, `area:tsa`
   Саставите захтев, парсирајте токен одговора, сачувајте `.tsr` поред архиве. Без унапред уписаног подразумеваног TSA-а; документујте како га изабрати.

7. **`martor verify FILE.wacz` — офлајн верификатор са јасним излазним кодовима** — `help wanted`, `area:cli`
   0 = све провере прођу, 1 = мењано, 2 = неподржано/неисправно. Исписујте сваку проверу.

8. **Тест-комплет за неовлашћене измене: превртање једног бајта у свакој датотеци архиве** — `good first issue`, `tests`
   Генеришите пробну архиву у тесту, преврните сваки опсег бајтова по једном, проверите да `verify` пада и каже где.

9. **Хватање подресурса странице (CSS, слике, srcset) уз VERIGA правила за издвајање веза** — `help wanted`, `area:capture`
   Проучите VERIGA-ин екстрактор (MIT) и пренесите правила; подразумевано поштујте robots.txt; уљудна ограничења брзине.

10. **Опционо хватање прегледачем преко DevTools протокола за странице богате JavaScript-ом** — `help wanted`, `area:capture`
   Иза cargo feature-а; прво белешка о дизајну (који прегледач, како снимати мрежни слој).
