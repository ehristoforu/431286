# Security policy

## Supported versions

| Version | Supported |
|---|---|
| `main` | yes |
| releases `0.1.x` | security fixes |
| older | no |

## Reporting

Do **not** open a public issue for a vulnerability. Contact the maintainers
privately (GitHub Security Advisory on this repository). Include:

- affected crate and version;
- minimal reproduction;
- impact (secret disclosure, memory safety, command injection, etc.);
- suggested fix, if known.

We aim to acknowledge within 72 hours and to publish an advisory after a fix is
available.

## Scope

In scope:

- parser memory safety and panics on hostile input;
- secret leakage in logs, errors, `Debug` or generated configs;
- SSH command injection;
- authentication bypass in the MTProto handshake or server user model;
- path traversal or unsafe file handling.

Out of scope:

- behaviour of third-party networks;
- legal status of a user's deployment;
- issues caused by running untrusted forks or modified binaries;
- denial of service against a user's own server.

## Practices in this repository

- No analytics, no telemetry, no remote logging.
- Secrets are redacted by key name before diagnostics.
- SSH arguments are validated, not shell-escaped ad hoc.
- Profiles are validated locally before start.
- CI checks that no keys or binaries are committed.
