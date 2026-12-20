# Nihil

**A Wayland desktop where nothing exists until it is declared.**

Nihil is a zero-trust tiling Wayland compositor. Isolation is where every
application starts, not a layer added on top: an empty namespace with none of
your files, no network and no view of other applications. Only what policy
grants is put there, and anything else is not denied but absent. `ENOENT`, not
`EACCES`.

> **Status: pre-implementation.** Nihil is specification-first and the
> specification is still being written. There is nothing to run yet.

## The specification

Nihil is built from its specification rather than documented after the fact.
Its book, in the [NixIPI spec](https://github.com/nixipi/nixipi-spec) at
[`books/nihil/`](https://github.com/nixipi/nixipi-spec/tree/main/books/nihil),
is the authoritative description of the system; the code will be an
implementation of it, and this repository pins the revision it implements.

Every requirement records the human decision behind it, quoted and marked as
stated, selected or derived. The prose is AI-assisted, so the quotes and the
code are the sources of truth.

```
nix run             # read the book at the pinned revision of the NixIPI spec
nix build .#book    # build it the way CI does
nix develop         # formatters and lints
```

## Contributing and security

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request. Report
vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

This repository moved from GitLab to GitHub. CI is pending migration; when it migrates, this line and `.gitlab-ci.yml` will be removed.

## License

AGPL-3.0-or-later. See [LICENSE](LICENSE).
