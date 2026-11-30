# MARTOR — prvních deset úkolů

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · **Čeština** · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Vytvořte je na GitHubu pomocí `scripts/create-issues.sh OWNER/REPO`. Úkol si přivlastníte komentářem u příslušného issue.

1. **Vyhodnotit `warc` vs `warcat` vs vlastní zapisovač; rozhodnutí zapsat do `docs/ADR-001.md`** — `help wanted`, `docs`, `area:warc`
   Porovnejte licence (jen slučitelné s MIT), API, údržbu, podporu gzip po záznamech. U každého vytvořte prototyp jednoho záznamu `response`.

2. **Zapsat záznamy WARC 1.1 request + response pro jeden HTTPS GET** — `help wanted`, `area:warc`
   Zahrňte `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`. Otestujte opětovným přečtením nezávislým čtečem.

3. **`WARC-Payload-Digest` a `WARC-Block-Digest` s vlastním SHA-256 ve stromu** — `good first issue`, `area:warc`
   Použijte `martor_core::sha256`; přidejte streamové API (`update`/`finish`), aby se velká těla nemusela vejít do paměti.

4. **Zabalit WACZ 1.1.1: `datapackage.json`, `pages.jsonl`, index CDXJ** — `help wanted`, `area:wacz`
   Zip bez komprese pro WARC. Musí se otevřít v ReplayWeb.page (zdokumentujte, jak jste to ověřili).

5. **Podepisování WACZ-Auth místním klíčem (nejdřív Ed25519)** — `help wanted`, `area:signing`
   Vytvořte `datapackage-digest.json` podle návrhu; odchylky od návrhu poznamenejte v kódu.

6. **Klient časových razítek RFC 3161 s konfigurovatelnou adresou TSA** — `help wanted`, `area:tsa`
   Sestavte požadavek, zpracujte token odpovědi, uložte `.tsr` vedle archivu. Žádná napevno zadaná výchozí TSA; zdokumentujte, jak si ji vybrat.

7. **`martor verify FILE.wacz` — offline ověřovač s jasnými návratovými kódy** — `help wanted`, `area:cli`
   0 = všechny kontroly prošly, 1 = zmanipulováno, 2 = nepodporováno/poškozeno. Vypište každou kontrolu.

8. **Sada testů proti manipulaci: přepnout jeden bajt v každém souboru archivu** — `good first issue`, `tests`
   Vygenerujte v testu vzorový archiv, každý rozsah bajtů jednou přepněte, ověřte, že `verify` selže a řekne kde.

9. **Zachytit podzdroje stránky (CSS, obrázky, srcset) pravidly VERIGA pro extrakci odkazů** — `help wanted`, `area:capture`
   Prostudujte extraktor VERIGA (MIT) a přeneste pravidla; ve výchozím stavu respektujte robots.txt; slušné limity rychlosti.

10. **Volitelné zachytávání v prohlížeči přes protokol DevTools pro stránky náročné na JavaScript** — `help wanted`, `area:capture`
   Za cargo feature; nejdřív návrhová poznámka (který prohlížeč, jak zaznamenat síťovou vrstvu).
