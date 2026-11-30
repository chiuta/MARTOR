# MARTOR — la unuaj dek taskoj

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · **Esperanto** · [Latina](ISSUES.la.md)

Kreu ilin en GitHub per `scripts/create-issues.sh OWNER/REPO`. Komentu en problemo por postuli ĝin.

1. **Taksu `warc` kontraŭ `warcat` kontraŭ propra skribilo; skribu la decidon en `docs/ADR-001.md`** — `help wanted`, `docs`, `area:warc`
   Komparu licencojn (nur MIT-kongruaj), API, prizorgadon, subtenon de gzip por ĉiu rikordo. Prototipu unu rikordon `response` per ĉiu.

2. **Skribu WARC 1.1-rikordojn request + response por unu HTTPS GET** — `help wanted`, `area:warc`
   Inkluzivu `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`. Testu per relegado per sendependa leganto.

3. **`WARC-Payload-Digest` kaj `WARC-Block-Digest` per la enarba SHA-256** — `good first issue`, `area:warc`
   Uzu `martor_core::sha256`; aldonu fluan API (`update`/`finish`), por ke grandaj korpoj ne devu ekkonveni en memoron.

4. **Pakigu WACZ 1.1.1: `datapackage.json`, `pages.jsonl`, CDXJ-indekso** — `help wanted`, `area:wacz`
   Zip sen kunpremo por la WARC. Devas malfermiĝi en ReplayWeb.page (dokumentu kiel vi kontrolis).

5. **Subskribo WACZ-Auth per loka ŝlosilo (unue Ed25519)** — `help wanted`, `area:signing`
   Produktu `datapackage-digest.json` laŭ la malneto; notu diferencojn disde la malneto en la kodo.

6. **RFC 3161-tempomarka kliento kun agordebla TSA-URL** — `help wanted`, `area:tsa`
   Konstruu la peton, analizu la respondan ĵetonon, konservu `.tsr` apud la arkivo. Neniu TSA fiksita en la kodo; dokumentu kiel elekti unu.

7. **`martor verify FILE.wacz` — senreta kontrolilo kun klaraj elirkodoj** — `help wanted`, `area:cli`
   0 = ĉiuj kontroloj sukcesas, 1 = malobservita, 2 = nesubtenata/misformita. Presu ĉiun kontrolon.

8. **Testaro kontraŭ malobservo: renversu unu bajton en ĉiu dosiero de arkivo** — `good first issue`, `tests`
   Generu specimenan arkivon en la testo, renversu ĉiun bajtan amplekson unufoje, asertu ke `verify` malsukcesas kaj diras kie.

9. **Kaptu subrimedojn de paĝo (CSS, bildoj, srcset) per la reguloj de VERIGA por ligila ĉerpado** — `help wanted`, `area:capture`
   Studu la ĉerpilon de VERIGA (MIT) kaj portu la regulojn; respektu robots.txt defaŭlte; ĝentilaj ritmolimoj.

10. **Laŭvola retumila kaptado per la protokolo DevTools por paĝoj riĉaj je JavaScript** — `help wanted`, `area:capture`
   Malantaŭ cargo-trajto; unue dezajna noto (kiu retumilo, kiel registri la retan tavolon).
