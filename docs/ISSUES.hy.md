# MARTOR. առաջին տասը խնդիրները

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · **Հայերեն** · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Ստեղծեք դրանք GitHub-ում `scripts/create-issues.sh OWNER/REPO` հրամանով։ Խնդիրը վերցնելու համար մեկնաբանություն թողեք դրա տակ։

1. **Գնահատել `warc`-ը, `warcat`-ը և սեփական գրիչը. որոշումը գրել `docs/ADR-001.md`-ում** — `help wanted`, `docs`, `area:warc`
   Համեմատել արտոնագրերը (միայն MIT-ի հետ համատեղելիները), API-ն, սպասարկումը, gzip-ի աջակցությունը ըստ գրառման։ Յուրաքանչյուրով նախատիպել մեկ `response` գրառում։

2. **Գրել WARC 1.1 request + response գրառումներ մեկ HTTPS GET-ի համար** — `help wanted`, `area:warc`
   Ներառել `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`։ Թեստավորել անկախ ընթերցիչով վերընթերցելով։

3. **`WARC-Payload-Digest` և `WARC-Block-Digest` ծրագրի ներսի SHA-256-ով** — `good first issue`, `area:warc`
   Օգտագործել `martor_core::sha256`. ավելացնել հոսքային API (`update`/`finish`), որպեսզի մեծ մարմինները հիշողության մեջ տեղավորվելու կարիք չունենան։

4. **WACZ 1.1.1-ի փաթեթավորում՝ `datapackage.json`, `pages.jsonl`, CDXJ ինդեքս** — `help wanted`, `area:wacz`
   Zip առանց սեղմման WARC-ի համար։ Պետք է բացվի ReplayWeb.page-ում (փաստաթղթավորել, թե ինչպես ստուգեցիք)։

5. **WACZ-Auth ստորագրում տեղական բանալիով (սկզբում Ed25519)** — `help wanted`, `area:signing`
   Ստեղծել `datapackage-digest.json` ըստ նախագծի (draft). նախագծից շեղումները նշել կոդում։

6. **RFC 3161 ժամանակային դրոշմի հաճախորդ՝ կարգավորվող TSA URL-ով** — `help wanted`, `area:tsa`
   Կառուցել հարցումը, վերլուծել պատասխանի թոքենը, պահել `.tsr`-ը արխիվի կողքին։ Ոչ մի կանխադրված TSA ներդրված չէ. փաստաթղթավորել, թե ինչպես ընտրել մեկը։

7. **`martor verify FILE.wacz`՝ անցանց ստուգիչ՝ հստակ ելքային կոդերով** — `help wanted`, `area:cli`
   0 = բոլոր ստուգումներն անցնում են, 1 = կեղծված, 2 = չաջակցվող/սխալ կառուցվածքով։ Տպել յուրաքանչյուր ստուգումը։

8. **Կեղծման թեստային փաթեթ՝ շրջել մեկ բայթ արխիվի յուրաքանչյուր ֆայլում** — `good first issue`, `tests`
   Թեստում ստեղծել նմուշային արխիվ, յուրաքանչյուր բայթային տիրույթը շրջել մեկ անգամ, ստուգել, որ `verify`-ը ձախողվում է և ասում է, թե որտեղ։

9. **Էջի ենթառեսուրսների (CSS, պատկերներ, srcset) գրավում VERIGA-ի հղումների արդյունահանման կանոններով** — `help wanted`, `area:capture`
   Ուսումնասիրել VERIGA-ի արդյունահանիչը (MIT) և տեղափոխել կանոնները. լռելյայն հարգել robots.txt-ը. քաղաքավարի արագության սահմանափակումներ։

10. **Ընտրովի զննարկչային գրավում DevTools արձանագրությամբ՝ JavaScript-ով ծանրաբեռնված էջերի համար** — `help wanted`, `area:capture`
   Cargo feature-ի հետևում. սկզբում՝ նախագծային գրություն (որ զննարկիչը, ինչպես գրանցել ցանցային շերտը)։
