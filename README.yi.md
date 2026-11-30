# MARTOR — פֿאָרענזישע וועב-כאַפּונג: WARC/WACZ מיט האַשעס, אונטערשריפֿטן און פֿאַרלעסלעכע צײַט-שטעמפּלען, אָפֿליין אָפּצופּרוּוון.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · **ייִדיש** · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

ווערסיע: 0.1.0-alpha.1 · צולעצט אַפּדעיטעד: 2026-11-22

🌐 https://martor.chiuta.ro

## סטאַטוס

פֿרי סקעלעט (פּרע-אַלפֿאַ): דער ארבעטס-פּלאַץ (workspace) בויט זיך און די טעסטן גייען דורך אין CI. יעדער פּלאַנירטער פֿונקציע איז אַן אָפֿענע אויפֿגאַבע אין `docs/issues/`.

## פּלאַנירטער אומפֿאַנג

- WARC 1.1 בקשה/ענטפֿער רעקאָרדס פֿאַר אַ HTTPS-כאַפּונג, מיט נוצלאַסט- און בלאָק-דיגעסטן (SHA-256).
- WACZ 1.1.1 פּאַקעטירונג: `datapackage.json`, `pages.jsonl` און אַ CDXJ אינדעקס.
- אונטערשרײַבן מיט אַ לאָקאַלן Ed25519 שליסל (WACZ-Auth) און פֿאַרלעסלעכע RFC 3161 צײַט-שטעמפּלען פֿון אַ קאָנפֿיגורירבאַרן TSA.
- `martor verify FILE.wacz`: אָפֿליין פֿאַריפֿיצירער מיט קלאָרע אויסגאַנג-קאָדן, געשטיצט דורך אַ טעסט-סוויטע קעגן פֿאַלשונג.
- כאַפּן פֿון סאַב-רעסורסן (CSS, בילדער, srcset) און, אויף ווילן, כאַפּן דורך אַ בראַוזער איבערן DevTools פּראָטאָקאָל.

קיין איינס פֿון דעם איז נאָך נישט אימפּלעמענטירט: יעדער פּונקט איז אַן אָפֿענע אויפֿגאַבע אין `docs/issues/`.

## בויען און טעסטירן

```bash
cargo test --workspace
cargo run -p martor-cli -- sha256 Cargo.toml
```

## מיטארבעטן

לייענט `CONTRIBUTING.md`, קלויבט אויס אַן אויפֿגאַבע מיט דער עטיקעט `good first issue` פֿון `docs/issues/` און עפֿנט אַ pull request. קיין בייטראָג איז נישט צו קליין: אַ טאַבעלע-שורה, אַ טעסט אָדער אַן איבערזעצונג צייל טאַקע.

## אומאָפּהענגיקע אימפּלעמענטאַציע

געשריבן לויט עפֿנטלעכע ספּעציפֿיקאַציעס און לערנביכער; קיין קוואַל-קאָד פֿון דריטע זײַטן ווערט נישט קאָפּירט (זעט `CLEANROOM.md`).

## דערלויבעניש

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## שטיצע

טרייד-פֿרײַ (trade-free): קיין נאָכשפּירן, קיין רעקלאַמע. אויב עס איז נוציק, קענט איר שטיצן דעם מחבר: https://buymeacoffee.com/echo.of.the.strings
