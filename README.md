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
The book in [`docs/`](docs/) is the authoritative description of the system;
the code will be an implementation of it.

Every requirement records the human decision behind it, quoted and marked as
stated, selected or derived. The prose is AI-assisted, so the quotes and the
code are the sources of truth.

```
nix run .#docs      # read the specification, with live reload
nix build .#book    # build it the way CI does
nix develop         # mdbook, cargo, formatters and lints
```

## Contributing and security

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a merge request. Report
vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

## License

AGPL-3.0-or-later. See [LICENSE](LICENSE).
