# MARTOR — првите десет задачи

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · **Македонски** · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Создајте ги на GitHub со `scripts/create-issues.sh OWNER/REPO`. Коментирајте на задачата за да ја преземете.

1. **Оценете `warc` наспроти `warcat` наспроти сопствен пишувач; напишете ја одлуката во `docs/ADR-001.md`** — `help wanted`, `docs`, `area:warc`
   Споредете лиценци (само компатибилни со MIT), API, одржување, поддршка за gzip по запис. Направете прототип на еден запис `response` со секој.

2. **Напишете WARC 1.1 записи request + response за еден HTTPS GET** — `help wanted`, `area:warc`
   Вклучете `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`. Тестирајте со повторно читање со независен читач.

3. **`WARC-Payload-Digest` и `WARC-Block-Digest` со вградениот SHA-256** — `good first issue`, `area:warc`
   Користете `martor_core::sha256`; додајте streaming API (`update`/`finish`) за големите тела да не мора да собираат во меморија.

4. **Спакувајте WACZ 1.1.1: `datapackage.json`, `pages.jsonl`, CDXJ-индекс** — `help wanted`, `area:wacz`
   Zip без компресија за WARC. Мора да се отвора во ReplayWeb.page (документирајте како сте провериле).

5. **WACZ-Auth потпишување со локален клуч (прво Ed25519)** — `help wanted`, `area:signing`
   Создајте `datapackage-digest.json` според нацртот; забележете ги отстапувањата од нацртот во кодот.

6. **Клиент за временски жиг RFC 3161 со прилагодлив URL на TSA** — `help wanted`, `area:tsa`
   Составете го барањето, парсирајте го токенот од одговорот, зачувајте `.tsr` покрај архивата. Без цврсто закодиран стандарден TSA; документирајте како да се избере.

7. **`martor verify FILE.wacz` — офлајн верификатор со јасни излезни кодови** — `help wanted`, `area:cli`
   0 = сите проверки поминуваат, 1 = менувано, 2 = неподдржано/неисправно. Испечатете ја секоја проверка.

8. **Сет тестови за менување: превртете еден бајт во секоја датотека од архивата** — `good first issue`, `tests`
   Генерирајте примерок на архива во тестот, превртете го секој опсег на бајти по еднаш, потврдете дека `verify` паѓа и каже каде.

9. **Заземање подресурси на страницата (CSS, слики, srcset) со правилата за извлекување на VERIGA** — `help wanted`, `area:capture`
   Проучете го екстракторот на VERIGA (MIT) и пренесете ги правилата; почитувајте robots.txt стандардно; учтиви ограничувања на брзина.

10. **Незадолжително заземање преку прелистувач со протоколот DevTools за страници со многу JavaScript** — `help wanted`, `area:capture`
   Зад cargo feature; прво белешка за дизајнот (кој прелистувач, како да се сними мрежниот слој).
