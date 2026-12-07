# ADR 0003 — Protocol versioning: REST, GraphQL, SSE and the event envelope

Status: Accepted. Phase 01 deliverable for ARC-01 ("versioned contracts") and the
01-01 plan bullet "Record … protocol versioning as ADRs".

## Context

ADR 0001 fixed the transport split (REST commands, authorized GraphQL queries, SSE
notifications) and ADR 0002 fixed the storage/delivery stack, but neither decides how the
platform's wire contracts evolve. Three contract surfaces exist and each already carries
or implies a version signal:

- `docs/openapi.yaml` — REST contract, `info.version: 0.1.0` (Phase 01 skeleton).
- `docs/EVENT-CATALOG.md` — event envelope `version` field: integer, starts at 1, bumped
  on breaking payload changes (MASTER-PROMPT §23 "versioning"); published type names are
  immutable.
- `docs/schema.graphql` — GraphQL authorized-query schema, no version marker yet.

MASTER-PROMPT §23 requires event versioning; ARC-01 requires "versioned contracts";
`docs/ARCHITECTURE.md:5` requires a "verified API contract and versioned adapter" for
integration with the existing PayMux application. Without a recorded decision, each
surface could drift independently and Phase 02+ would invent incompatible rules.

## Decision

**One version per contract surface, one direction of change: additive by default,
breaking only by explicit version bump.**

1. **REST (`docs/openapi.yaml`).** `info.version` is the contract version, semver:
   - patch — documentation/description fixes, no schema change;
   - minor — additive changes only (new optional request field, new response field, new
     endpoint, new enum value in a response);
   - major — breaking changes (removing/renaming a field, tightening a required request
     field, changing a field type or meaning, removing an endpoint).
   Financial command semantics (idempotency key behavior, state transitions) may not
   change within a major version. Clients pin a major version and must tolerate additive
   fields they do not know (same rule as event consumers below). The legacy PayMux
   integration runs behind the "versioned adapter" of `ARCHITECTURE.md:5`: the adapter
   pins one contract version and upgrades deliberately, never silently.
2. **Event envelope (`docs/EVENT-CATALOG.md`).** Per-event-type integer `version`,
   starting at 1, bumped only on a breaking payload change (removing/renaming a field,
   changing a field type or meaning). Additive payload fields do not bump it; consumers
   must ignore unknown additive fields. Published event type names are immutable — a
   semantic change that cannot be expressed as a version bump gets a new type name
   instead of a rename (naming convention already in the catalog). Consumers pin a
   supported version range and fail closed outside it for financial events.
3. **GraphQL (`docs/schema.graphql`).** Schema changes are additive only: new query,
   new field, new type. Removing or changing an existing field/type is a breaking change
   and requires a major-version note in the schema header plus coordination with the
   authorized-query clients in the same release train. No field is removed within a
   release train.
4. **SSE.** SSE carries the same event envelope as the outbox (the `version` field above);
   resume-from-last-event-ID and dedup (MASTER-PROMPT §29) are version-independent. An
   SSE stream has no separate version.
5. **Migrations are versioned separately** (MASTER-PROMPT §24: "Version migrations") —
   schema migration versions are not contract versions and never substitute for them.
6. **Recording rule.** Every breaking bump updates the surface's version in the same
   change that introduces it (`info.version`, envelope `version`, GraphQL header note)
   and is called out in the Phase deliverable for that change. Additive changes update
   the surface but do not require an ADR.

## Consequences

- `docs/EVENT-CATALOG.md`'s `version` field and naming convention become normative under
  this ADR rather than standing alone.
- Phase 02+ implements `sm_*` and `db_*` tests against contract version 0.1.0 / envelope
  version 1; contract drift is caught by the G06 API Contract Tests gate against
  `docs/openapi.yaml`.
- The PayMux adapter has a defined upgrade path: pin → verify → bump.

## References

- `docs/adr/0001-rust-runtime-and-settlement-boundary.md` — transport split (REST /
  GraphQL / SSE).
- `docs/EVENT-CATALOG.md` — envelope `version` field, naming convention, delivery
  guarantees §6 (versioning).
- `docs/openapi.yaml` — `info.version: 0.1.0`.
- `docs/schema.graphql` — authorized-query schema skeleton.
- `docs/ARCHITECTURE.md:5` — verified API contract and versioned adapter.
- MASTER-PROMPT §23 (event versioning), §24 (version migrations), §29 (SSE resume).
- `.planning/REQUIREMENTS.md` ARC-01 — "versioned contracts".
