# Security Policy

## Supported Versions

Security fixes land on the `0.2.x` release line. Versions prior to `0.2.0` do not receive security patches.

## Security Model

Badbatch reads recorded run records, stamps, current-state digest lists, and optional local fixture directories, and writes documents to standard output only. The library executes no recall actions, spawns no subprocesses, performs zero network access, and holds zero credentials. All parsing and judgment seams fail closed on malformed inputs, missing proposals, or unclosed blocks before any document is emitted.

## Reporting a Vulnerability

Do not open a public issue for a suspected security vulnerability. Report vulnerabilities privately through [GitHub Security Advisories](https://github.com/david-engelmann/badbatch/security/advisories/new) with a minimal synthetic run record, stamp, or fixture, the affected version, and the contract obligation involved. Every report receives an initial review within seven days, and confirmed fixes ship with a regression pin in the test suite before public disclosure.
