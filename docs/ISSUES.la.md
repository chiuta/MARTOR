# MARTOR — prima decem munera

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · **Latina**

Crea ea in GitHub per `scripts/create-issues.sh OWNER/REPO`. In quaestione commentare ut eam suscipias.

1. **`warc` contra `warcat` contra scriptorem proprium aestima; decisionem in `docs/ADR-001.md` scribe** — `help wanted`, `docs`, `area:warc`
   Licentias compara (solum MIT-compatibiles), API, curam, sustentationem gzip per tabulam. Cum quoque unam tabulam `response` prototypa.

2. **Tabulas WARC 1.1 request + response pro uno GET HTTPS scribe** — `help wanted`, `area:warc`
   `WARC-Date`, `WARC-Payload-Digest: sha256:…`, `WARC-Target-URI` include. Relegendo cum lectore independenti proba.

3. **`WARC-Payload-Digest` et `WARC-Block-Digest` cum SHA-256 in arbore** — `good first issue`, `area:warc`
   `martor_core::sha256` utere; API fluens (`update`/`finish`) adde ut corpora magna in memoriam non capienda sint.

4. **WACZ 1.1.1 compone: `datapackage.json`, `pages.jsonl`, index CDXJ** — `help wanted`, `area:wacz`
   Zip sine compressione pro WARC. In ReplayWeb.page aperiri debet (documenta quomodo probaveris).

5. **Subscriptio WACZ-Auth cum clave locali (Ed25519 primum)** — `help wanted`, `area:signing`
   `datapackage-digest.json` secundum schema praebe; discrepantias a schemate in codice nota.

6. **Cliens stampae temporis RFC 3161 cum URL TSA configurabili** — `help wanted`, `area:tsa`
   Petitionem construe, signum responsi analyza, `.tsr` iuxta archivum serva. Nullus TSA praefinitus in codice; documenta quomodo eligatur.

7. **`martor verify FILE.wacz` — verificator offline cum codicibus exitus claris** — `help wanted`, `area:cli`
   0 = omnes probationes transeunt, 1 = adulteratum, 2 = non sustentatum/malformatum. Quamque probationem imprime.

8. **Series probationum adulterationis: unum byte in quoque fasciculo archivi muta** — `good first issue`, `tests`
   Archivum exemplar in probatione genera, quemque ambitum bytorum semel muta, adfirma `verify` deficere et ubi dicere.

9. **Subresources paginae (CSS, imagines, srcset) cum regulis extractionis nexuum VERIGA cape** — `help wanted`, `area:capture`
   Extractorem VERIGA (MIT) stude et regulas transfer; robots.txt praefinite observa; limites frequentiae urbani.

10. **Captura navigatri optionalis per protocollum DevTools pro paginis JavaScript-gravibus** — `help wanted`, `area:capture`
   Post feature cargo; primum nota consilii (quod navigatrum, quomodo stratum retis registretur).
