# Changelog

**English** · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Unreleased]

- fff-kit 1.8.5: bara de zoom nu mai acoperă controale; anularea importului și sincronizarea nu mai pierd date.

## [0.1.0-alpha.2] - 2026-12-26

### Added
- `martor check-update`: asks GitHub (the releases, or the tags when there is none) whether a newer version exists. Only when you run it, through the system `curl`, after saying that `api.github.com` will see your IP address; nothing is downloaded or installed.
- Presentation page: canonical address, Open Graph address/site/locale, `twitter:card`, referrer policy, a longer meta description and a `SoftwareApplication` JSON-LD block; `robots.txt` and `sitemap.xml`.

### Fixed
- The presentation page (`index.html`) ran without its own script: the page script had changed but its SHA-256 hash in the Content-Security-Policy `<meta>` had not, so browsers refused to run it (no language switch, no theme switch, no task list). The hash matches the script again.
- `scripts/sync-version.py` writes the version inside that script: it now recomputes the Content-Security-Policy hashes of the page after stamping (and `--check` reports a stale hash), so the next version bump cannot switch the page script off again.

### Changed
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY and CLEANROOM are now complete, single-language documents in all eight languages (they were bilingual English/Romanian).
- README in English, Romanian, French, Italian, Spanish, Portuguese, German and Hungarian: new “Planned scope” section (derived from `docs/issues/`) and ISO dates.

## [0.1.0-alpha.1] - 2026-11-18

### Added
- Workspace skeleton (0.1.0-alpha.1): `martor-core` with a tested starting module, `martor-cli`, CI, contributor documents and the first ten tasks (`docs/issues/`).
