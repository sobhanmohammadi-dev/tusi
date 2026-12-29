# Security Policy

## Supported versions

| Version | Supported |
| --- | --- |
| 0.1.x | Yes |
| Other versions | No |

## Reporting a vulnerability

Do not report security problems in a public issue, discussion, or pull
request. Use the **Report a vulnerability** button on the repository
**Security** tab, or send a private report to the maintainers through the
contact method in the repository profile.

Include if possible:

- A description of the problem and its impact.
- Steps to reproduce it, with a minimal input.
- The affected version, commit hash, and platform.
- Any suggested fix.

You should get an initial reply within 7 days. Maintainers will confirm the
problem, prepare a fix, and publish an advisory when the fix is available.

## Scope

Tusi is a mathematical library. Relevant security topics include:

- Panics, unbounded memory use, or unbounded run time from untrusted input.
  Parsers, serialization, and symbolic rewriting are designed for
  adversarial input.
- Incorrect results that could cause a safety problem in a downstream
  application. Report these as security issues if the impact is a safety
  risk in real use.
- Problems in CI or release workflows, such as release version checks that
  permit a version at or above `1.0.0`.
- Supply-chain problems in the build or release process.

## Resource limits

The library documents resource limits for parsers, serialization, and
rewriting as those modules are added. A missing limit is a topic for review
and can be reported through a normal issue if there is no safety impact.

## Dependency policy

- The crate has no third-party dependencies in v0.1.0.
- New dependencies need a clear reason and a review in the pull request.
- The security workflow runs a RustSec advisory audit on the lockfile.
