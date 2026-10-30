<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Enumerations

{{#quote O-f785ab}}

Every table on this page is rendered from `docs/data/`. Those TOML files are the
single source of truth: the book renders them here and the NixOS module reads
the same files, so an enumeration cannot drift between the specification and the
implementation. Nothing on this page is hand-written, and nothing that appears
here may be hand-written into another chapter.

Each enumeration carries its own provenance, shown with it below. Entries carry
no requirements of their own — where an entry needs normative force, the
requirement lives in the chapter that governs it and refers to the entry by
name.

## Method

### Provenance classes

{{#data provenance-classes}}

### Requirement areas

{{#data areas}}

### Commit scopes

{{#data scopes}}

### Retired identifiers

{{#data retired}}

## Foundations

### Unconfined axes

{{#data unconfined-axes}}

## Configuration

### Ownership values

{{#data ownership-values}}

### Configuration submodules

{{#data submodules}}

### Reserved providers

{{#data reserved-providers}}

## Isolation

### Namespaces per subject

{{#data namespaces}}

## Provision

### Path grant modes

{{#data path-modes}}

### System provision sets

{{#data provision-sets}}

### Device classes

{{#data device-classes}}

### Named capabilities

{{#data capabilities}}

### Wayland base set

{{#data protocols}}

### Per-subject limits

{{#data limits}}

### Limit breach responses

{{#data breach-responses}}

## Session services

### Portals

{{#data portals}}

## Lifecycle

### Lock escalation actions

{{#data escalation-actions}}

## Control

### Control verbs

{{#data ctl-verbs}}

## System

### Prerequisites and assertions

{{#data prerequisites}}
