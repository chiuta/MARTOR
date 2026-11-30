# MARTOR — די ערשטע צען אויפֿגאַבעס

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · **ייִדיש** · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

שאַפֿט זיי אין GitHub מיט `scripts/create-issues.sh OWNER/REPO`. שרײַבט אַ קאָמענטאַר אין אַן issue כּדי עס צו נעמען.

1. **אָפּשאַצן `warc` קעגן `warcat` קעגן אַן אייגענעם שרײַבער; שרײַבט די באַשלוס אין `docs/ADR-001.md`** — `help wanted`, `docs`, `area:warc`
   פֿאַרגלײַכט ליצענצן (נאָר MIT־קאָמפּאַטיבל), API, וואַרטונג, שטיצע פֿאַר gzip פּער רעקאָרד. מאַכט אַ פּראָטאָטיפּ פֿון איין `response`־רעקאָרד מיט יעדן.

2. **שרײַבט WARC 1.1 request + response רעקאָרדס פֿאַר אַ איינציקן HTTPS GET** — `help wanted`, `area:warc`
   אײַנגעשלאָסן `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`. טעסט דורך איבערלייענען מיט אַן אומאָפּהענגיקן לייענער.

3. **`WARC-Payload-Digest` און `WARC-Block-Digest` מיטן SHA-256 אין דעם בוים** — `good first issue`, `area:warc`
   נוצט `martor_core::sha256`; לייגט צו אַ סטרים־API (`update`/`finish`) כּדי גרויסע ביכער זאָלן נישט דאַרפֿן אַרײַנפּאַסן אין דעם זכּרון.

4. **פּאַקעט אַ WACZ 1.1.1: `datapackage.json`, `pages.jsonl`, CDXJ־אינדעקס** — `help wanted`, `area:wacz`
   Zip אָן קאָמפּרעסיע פֿאַר דעם WARC. מוז זיך עפֿענען אין ReplayWeb.page (דאָקומענטירט ווי איר האָט דאָס געפּריפֿט).

5. **WACZ-Auth אונטערשריפֿט מיט אַ לאָקאַלן שליסל (Ed25519 צוערשט)** — `help wanted`, `area:signing`
   פּראָדוצירט `datapackage-digest.json` לויט דעם ענטווערפֿל; באַמערקט אָפּווײַכונגען פֿון דעם ענטווערפֿל אין דעם קאָד.

6. **RFC 3161 צײַט־שטעמפּל־קליענט מיט אַ קאָנפֿיגורירבאַרער TSA־URL** — `help wanted`, `area:tsa`
   בויט די בקשה, פּאַרסירט דעם ענטפֿער־טאָקען, שפּײַכלערט `.tsr` לעבן דעם אַרכיוו. קיין TSA ווערט נישט האַרט־קאָדירט פֿון אַנהייב; דאָקומענטירט ווי אויסצוקלײַבן איינעם.

7. **`martor verify FILE.wacz` — אָפֿלײַן־וועריפֿיקאַטאָר מיט קלאָרע exit־קאָדן** — `help wanted`, `area:cli`
   0 = אַלע פּריפֿונגען גייען דורך, 1 = געפֿעלשט, 2 = נישט געשטיצט/פֿאַרקריפּלט. דרוקט יעדע פּריפֿונג.

8. **טעסט־סוויטע פֿאַר פֿעלשונג: ענדערט איין בייט אין יעדער טעקע פֿון אַן אַרכיוו** — `good first issue`, `tests`
   גענערירט אַ ביישפּיל־אַרכיוו אין דעם טעסט, טוישט יעדן בייט־אינטערוואַל איין מאָל, באַשטעטיקט אַז `verify` פֿאַלט דורך און זאָגט וווּ.

9. **כאַפּן די אונטער־רעסורסן פֿון אַ זײַט (CSS, בילדער, srcset) מיט VERIGA׳ס לינק־אַרויסציִען־כּללים** — `help wanted`, `area:capture`
   שטודירט VERIGA׳ס עקסטראַקטאָר (MIT) און אַריבערפֿירט די כּללים; רעספּעקטירט robots.txt פֿון אַנהייב; העפֿלעכע גיכקייט־באַגרענעצונגען.

10. **אָפּציאָנעלער בראַוזער־כאַפּונג דורך דעם DevTools־פּראָטאָקאָל פֿאַר JavaScript־שווערע זײַטן** — `help wanted`, `area:capture`
   הינטער אַ cargo feature; דיזיין־נאָטיץ צוערשט (וועלכער בראַוזער, ווי אַזוי צו רעקאָרדירן די נעץ־שיכטע).
