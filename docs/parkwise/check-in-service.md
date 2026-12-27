# ParkWise Check-in Service

## Purpose

CheckInService coordinates vehicle entry and supports two slot-selection modes:

- **Automatic:** choose the first eligible slot using floor number, then slot number.
- **Manual:** the attendant selects a slot from the complete eligible-slot list returned by get_available_slots.

Both modes converge on the same persistence operation. The SQLite repository revalidates the selected slot inside a write transaction before creating the session.

## Structure

- models/check_in.rs: request, selection mode, and transaction command.
- models/available_slot.rs: safe slot data returned to the presentation layer.
- models/parking_ticket.rs: safe entry-ticket result.
- domain/rules/check_in_rules.rs: registration and vehicle-type normalization.
- domain/rules/slot_allocation_rules.rs: deterministic automatic selection.
- services/check_in_service.rs: check-in orchestration and operator attribution.
- repository/interfaces/check_in_repository.rs: persistence contract.
- repository/implementations/sqlite_check_in_repository.rs: eligible-slot query and atomic SQLite write.
- errors/check_in_error.rs: domain-facing errors and safe messages.

## Public service operations

```rust
get_available_slots(vehicle_type: &str) -> Result<Vec<AvailableSlot>, CheckInError>

check_in(request: CheckInRequest, operator: &Operator) -> Result<ParkingTicket, CheckInError>
```

The request selects SlotSelection::Automatic or SlotSelection::Manual { slot_id }. The operator is obtained by the Tauri command from SessionManager; the frontend must not submit an arbitrary operator ID.

## Eligible-slot rules

A slot is listed only when its status is AVAILABLE, its floor is active, its configured vehicle type matches the normalized requested vehicle type, and it has no ACTIVE parking session.

All matching slots are returned, ordered by floor number and then slot number (case-insensitively). The returned list is a snapshot, not a reservation. The selected slot is checked again during check-in.

## Transaction boundary

SqliteCheckInRepository::create_check_in uses one BEGIN IMMEDIATE transaction to:

1. Revalidate that the selected slot exists, is active, available, and compatible.
2. Find the vehicle and reject a vehicle-type mismatch.
3. Reject a vehicle that already has an active session.
4. Read the configured hourly rate in paise.
5. Create the vehicle if it does not already exist.
6. Insert the ACTIVE parking session with operator ID and tariff snapshot.
7. Commit.

Any error before commit drops the transaction and rolls back all writes. The repository borrows one mutable rusqlite::Connection; it does not open independent connections for individual operations.

The database has partial unique indexes enforcing one active session per slot and one active session per vehicle. The immediate transaction serializes competing writers, while the indexes remain the final integrity guard.

## Initial database schema

initialize_database creates the operator, floor, slot, vehicle, settings, and session tables, plus the active-session indexes. The tariff is intentionally not seeded: check-in fails safely until the facility configures parking_settings.hourly_rate_paise.

Money is stored in integer paise for this workflow. parking_sessions.hourly_rate_snapshot_paise preserves the tariff applicable at entry.

## Vehicle identity policy

Registration numbers are trimmed of ASCII whitespace and uppercased. Only ASCII letters, digits, and hyphens are accepted. Vehicle type values are trimmed and uppercased; the supported category vocabulary is supplied by the facility's slot configuration.

An existing vehicle whose stored type differs from the submitted type is rejected. Check-in does not silently rewrite vehicle identity data.

## Tests

Run:

```powershell
cargo test --manifest-path src-tauri/Cargo.toml --test check_in_service_tests
cargo test --manifest-path src-tauri/Cargo.toml
```

Integration tests cover full manual slot listing, automatic ordering, manual allocation, stale/unavailable slots, incompatible vehicle types, duplicate active vehicle sessions, inactive floors, missing-tariff rollback, operator attribution, and persisted tariff snapshots.

## Current boundary

This implementation provides the Rust service and SQLite persistence layer. It does not yet add Tauri commands or frontend screens. Those should be wired after the application's database connection lifecycle is established, with SessionManager supplying the authenticated operator.