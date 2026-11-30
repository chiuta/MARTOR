# MARTOR — prvých desať úloh

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · **Slovenčina** · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Vytvorte ich na GitHube pomocou `scripts/create-issues.sh OWNER/REPO`. Úlohu si zaberiete komentárom v issue.

1. **Vyhodnotiť `warc` vs `warcat` vs vlastný zapisovač; rozhodnutie zapísať do `docs/ADR-001.md`** — `help wanted`, `docs`, `area:warc`
   Porovnať licencie (iba zlučiteľné s MIT), API, údržbu, podporu gzip po záznamoch. Prototypovať jeden záznam `response` s každým z nich.

2. **Zapísať záznamy WARC 1.1 request + response pre jeden HTTPS GET** — `help wanted`, `area:warc`
   Zahrnúť `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI`. Otestovať opätovným prečítaním nezávislým čítačom.

3. **`WARC-Payload-Digest` a `WARC-Block-Digest` s vlastným SHA-256 v strome** — `good first issue`, `area:warc`
   Použiť `martor_core::sha256`; pridať streamovacie API (`update`/`finish`), aby sa veľké telá nemuseli zmestiť do pamäte.

4. **Zbaliť WACZ 1.1.1: `datapackage.json`, `pages.jsonl`, index CDXJ** — `help wanted`, `area:wacz`
   Zip bez kompresie pre WARC. Musí sa otvoriť v ReplayWeb.page (zdokumentovať, ako ste to overili).

5. **Podpisovanie WACZ-Auth lokálnym kľúčom (najprv Ed25519)** — `help wanted`, `area:signing`
   Vytvoriť `datapackage-digest.json` podľa návrhu; odchýlky od návrhu zaznamenať v kóde.

6. **Klient časovej pečiatky RFC 3161 s nastaviteľnou URL adresou TSA** — `help wanted`, `area:tsa`
   Zostaviť požiadavku, spracovať token odpovede, uložiť `.tsr` vedľa archívu. Žiadna TSA nie je pevne zadaná; zdokumentovať, ako si ju vybrať.

7. **`martor verify FILE.wacz` — offline overovač s jasnými návratovými kódmi** — `help wanted`, `area:cli`
   0 = všetky kontroly prešli, 1 = zmanipulované, 2 = nepodporované/poškodené. Vypísať každú kontrolu.

8. **Sada testov manipulácie: zmeniť jeden bajt v každom súbore archívu** — `good first issue`, `tests`
   V teste vygenerovať ukážkový archív, každý rozsah bajtov raz zmeniť, overiť, že `verify` zlyhá a povie kde.

9. **Zachytávať podzdroje stránky (CSS, obrázky, srcset) podľa pravidiel extrakcie odkazov z VERIGA** — `help wanted`, `area:capture`
   Preštudovať extraktor VERIGA (MIT) a preniesť pravidlá; štandardne rešpektovať robots.txt; zdvorilé limity rýchlosti.

10. **Voliteľné zachytávanie prehliadačom cez protokol DevTools pre stránky náročné na JavaScript** — `help wanted`, `area:capture`
   Za feature v cargo; najprv návrhová poznámka (ktorý prehliadač, ako zaznamenať sieťovú vrstvu).
