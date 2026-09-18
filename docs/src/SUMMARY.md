<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Summary

[Nihil](index.md)

# I — Foundations

- [Foundations](foundations/index.md)
  - [Thesis](foundations/thesis.md)
  - [Threat model](foundations/threat-model.md)
  - [Mechanism and provision](foundations/mechanism-and-provision.md)
  - [Subjects](foundations/subjects.md)
  - [Identity and state](foundations/identity.md)
  - [Lifetimes](foundations/lifetimes.md)
  - [Namespace operations and the keeper](foundations/keeper.md)
  - [User namespace mapping](foundations/uid-mapping.md)
  - [Non-subjects](foundations/non-subjects.md)
  - [Unconfined subjects](foundations/unconfined.md)

# II — Configuration

- [Configuration](configuration/index.md)
  - [Ownership](configuration/ownership.md)
  - [Trust classes](configuration/trust-classes.md)
  - [Conflict resolution](configuration/conflicts.md)
  - [Missing or malformed configuration](configuration/missing-config.md)
  - [The ownership map](configuration/ownership-map.md)
  - [Front-ends and the interchange format](configuration/front-ends.md)
  - [The policy compiler](configuration/compiler.md)

# III — Policy

- [Policy](policy/index.md)
  - [Tiers](policy/tiers.md)
  - [zero](policy/zero.md)
  - [Declarable closures](policy/closures.md)
  - [The lock file](policy/lock-file.md)
  - [Reload](policy/reload.md)
  - [Handlers](policy/handlers.md)
  - [Workspace constraints](policy/workspace-constraints.md)

# IV — Isolation

- [Isolation](isolation/index.md)
  - [Namespaces](isolation/namespaces.md)
  - [The PID namespace and its costs](isolation/pid-namespace.md)
  - [Runtime directory and cgroups](isolation/cgroups.md)
  - [The private home and paths](isolation/private-home.md)
  - [Seccomp](isolation/seccomp.md)
  - [Reach beyond the subject](isolation/reach.md)

# V — Provision

- [Provision](provision/index.md)
  - [Provision reference](provision/reference.md)
  - [System provision sets](provision/system-sets.md)
  - [Display and GPU](provision/display-and-gpu.md)
  - [Devices](provision/devices.md)
  - [Network and nihilnet](provision/network.md)
  - [Limits](provision/limits.md)

# VI — Session services

- [Session services](session/index.md)
  - [D-Bus](session/dbus.md)
  - [Portals](session/portals.md)
  - [Permission prompts](session/prompts.md)
  - [File delivery](session/file-delivery.md)
  - [PipeWire](session/pipewire.md)
  - [XWayland](session/xwayland.md)

# VII — Compositor

- [Compositor](compositor/index.md)
  - [Layout](compositor/layout.md)
  - [Zoom and MetaTile](compositor/zoom.md)
  - [Maximize, fullscreen, minimize](compositor/window-states.md)
  - [Focus](compositor/focus.md)
  - [Transfer channels](compositor/transfer.md)
  - [Workspaces and outputs](compositor/workspaces.md)
  - [Input](compositor/input.md)

# VIII — Shell

- [Shell](shell/index.md)
  - [Native components](shell/native-components.md)
  - [Subject widgets](shell/subject-widgets.md)
  - [Placements and slots](shell/placements.md)
  - [Trust chrome](shell/trust-chrome.md)
  - [Shell configuration](shell/configuration.md)

# IX — Renderer

- [Renderer](renderer/index.md)
  - [The presentation seam](renderer/seam.md)
  - [Backends](renderer/backends.md)
  - [Quality tiers and software rendering](renderer/quality-tiers.md)

# X — Lifecycle

- [Lifecycle](lifecycle/index.md)
  - [Greeter](lifecycle/greeter.md)
  - [Lock](lifecycle/lock.md)
  - [Autostart and services](lifecycle/autostart.md)
  - [Crash and recovery](lifecycle/crash.md)

# XI — Control and diagnostics

- [Control and diagnostics](control/index.md)
  - [The control socket](control/socket.md)
  - [Command surface](control/commands.md)
  - [Diagnostics](control/diagnostics.md)

# XII — Reference

- [Reference](reference/index.md)
  - [Enumerations](reference/enumerations.md)
  - [System prerequisites](reference/prerequisites.md)
  - [Performance budget](reference/performance.md)
  - [Nihil requirement index](reference/requirements.md)
  - [Quote index](reference/quotes.md)
  - [Commitment index](reference/commitments.md)
  - [Derived index](reference/derived.md)
  - [Option index](reference/options.md)

# XIII — Guides

- [Guides](guides/index.md)
  - [Migration and onboarding](guides/migration.md)
  - [Appliance and kiosk](guides/appliance.md)
  - [Testing and development](guides/testing.md)

# XIV — Non-goals and roadmap

- [Non-goals and roadmap](roadmap/index.md)
  - [Non-goals](roadmap/non-goals.md)
  - [Accepted costs](roadmap/accepted-costs.md)
  - [Post-v1](roadmap/post-v1.md)
  - [v1.1 — the browser client](roadmap/browser-client.md)

# XV — Changelog

- [Changelog](changelog/index.md)

# XVI — Method

- [Method](method/index.md)
  - [Provenance](method/provenance.md)
  - [Requirement identifiers](method/identifiers.md)
  - [Conventions](method/conventions.md)
  - [Security disclosure](method/security.md)
  - [SECURITY.md](method/security-policy.md)
