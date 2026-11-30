# MARTOR — Վեբ-էջերի դատաբժշկական (ֆորենզիկ) գրանցում․ WARC/WACZ՝ հեշերով, ստորագրություններով և վստահելի ժամանակային դրոշմներով, ստուգելի առանց ցանցի։

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · **Հայերեն** · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Տարբերակ: 0.1.0-alpha.1 · Վերջին թարմացումը: 2026-11-22

🌐 https://martor.chiuta.ro

## Կարգավիճակ

Վաղ կմախք (նախաալֆա)․ աշխատանքային տարածքը (workspace) կառուցվում է, և թեստերը CI-ում անցնում են։ Յուրաքանչյուր պլանավորված հնարավորություն բաց խնդիր է `docs/issues/`-ում։

## Պլանավորված շրջանակ

- WARC 1.1 հարցման/պատասխանի գրառումներ HTTPS գրանցման համար՝ բովանդակության և բլոկի ամփոփումներով (SHA-256)։
- WACZ 1.1.1 փաթեթավորում․ `datapackage.json`, `pages.jsonl` և CDXJ ինդեքս։
- Ստորագրում տեղային Ed25519 բանալիով (WACZ-Auth) և RFC 3161 վստահելի ժամանակային դրոշմներ կարգավորվող TSA-ից։
- `martor verify FILE.wacz`․ անցանց ստուգիչ՝ հստակ ելքային կոդերով, որին աջակցում է կեղծման դեմ թեստերի հավաքածու։
- Ենթառեսուրսների (CSS, պատկերներ, srcset) գրանցում և, ըստ ցանկության, գրանցում դիտարկիչով DevTools արձանագրության միջոցով։

Սրանցից ոչինչ դեռ իրականացված չէ․ յուրաքանչյուր կետ բաց խնդիր է `docs/issues/`-ում։

## Կառուցում և թեստավորում

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## Ներդրում

Կարդացեք `CONTRIBUTING.md`-ը, `docs/issues/`-ից ընտրեք `good first issue` պիտակով խնդիր և բացեք pull request։ Ոչ մի ներդրում շատ փոքր չէ․ հաշվում է աղյուսակի տողը, թեստը կամ թարգմանությունը։

## Անկախ իրականացում

Գրված է հանրային ճշգրտումների և դասագրքերի հիման վրա․ երրորդ կողմի ոչ մի սկզբնական կոդ չի պատճենվել (տե՛ս `CLEANROOM.md`)։

## Արտոնագիր

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Աջակցություն

Առանց առևտրի (trade-free)․ առանց հետևման, առանց գովազդի։ Եթե օգտակար է, կարող եք աջակցել հեղինակին․ https://buymeacoffee.com/echo.of.the.strings
