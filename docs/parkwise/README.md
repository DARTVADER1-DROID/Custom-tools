# ParkWise — MVP Database & Workflow Design

## 1. Purpose

For the implemented operator-account creation flow, see [Registration Service](registration-service.md), which documents validation, password hashing, persistence, errors, tests, and current integration boundaries. For vehicle entry, see [Check-in Service](check-in-service.md), which documents automatic/manual slot allocation, eligible-slot listing, atomic session creation, and tests.


ParkWise is a single-facility parking management application for a parking facility with multiple floors. It supports the manual vehicle entry and exit process, parking-slot availability, fee calculation, and payment confirmation.

The MVP is intentionally small and is also a learning project for layered architecture and clean separation of responsibilities.

### MVP boundaries

- One application actor: **Admin / parking attendant**.
- Customers do not create accounts or log in. They are external participants in the parking process.
- No reservations or pre-booking.
- No ANPR, camera, barrier, sensor, or other hardware integration.
- UPI QR payment is handled outside the application; the attendant manually confirms payment in the MVP.
- One parking facility is in scope. Floors and slots belong to that facility implicitly.
- The application records a vehicle by registration number and vehicle type.

## 2. Entity relationship diagram

The diagram below shows the seven tables in the proposed MVP schema and their cardinalities.

```mermaid
erDiagram
    USERS ||--o{ PARKING_SESSIONS : registers
    VEHICLES ||--o{ PARKING_SESSIONS : has
    PARKING_SLOTS ||--o{ PARKING_SESSIONS : assigned_to
    PARKING_FLOORS ||--|{ PARKING_SLOTS : contains
    PARKING_SESSIONS ||--o| PAYMENTS : has
    PARKING_SETTINGS {
        bigint setting_id PK
        decimal hourly_rate
        int grace_period_minutes
    }
    USERS {
        bigint user_id PK
        varchar username UK
        varchar password_hash
        timestamp created_at
    }
    PARKING_FLOORS {
        bigint floor_id PK
        varchar floor_name
        int floor_number UK
        boolean is_active
    }
    PARKING_SLOTS {
        bigint slot_id PK
        bigint floor_id FK
        varchar slot_number
        varchar vehicle_type
        varchar status
    }
    VEHICLES {
        bigint vehicle_id PK
        varchar registration_number UK
        varchar vehicle_type
        timestamp created_at
    }
    PARKING_SESSIONS {
        bigint session_id PK
        varchar ticket_number UK
        bigint vehicle_id FK
        bigint slot_id FK
        bigint registered_by_user_id FK
        timestamp entry_time
        timestamp exit_time "nullable"
        decimal hourly_rate_snapshot
        decimal total_amount "nullable"
        varchar status
    }
    PAYMENTS {
        bigint payment_id PK
        bigint session_id FK,UK
        decimal amount
        varchar payment_method
        varchar status
        timestamp paid_at "nullable"
    }
```

**Cardinality guide**

- One floor contains many slots; every slot belongs to one floor.
- A slot can be used by many parking sessions over time; each session refers to one slot.
- A vehicle can have many parking sessions over time; each session refers to one vehicle.
- One admin user can register many sessions; each session records the user who registered it.
- A session can have no payment yet or one payment in the MVP. The unique constraint on `payments.session_id` enforces at most one payment record per session.
- `parking_settings` is standalone configuration and has no relationship to operational records.

## 3. Table responsibilities and normalization

### `users`

Stores the login identity for the admin/attendant.

| Column | Meaning |
| --- | --- |
| `user_id` (PK) | Internal user identifier |
| `username` (UNIQUE) | Login name |
| `password_hash` | Secure password hash; never store a plain-text password |
| `created_at` | Account creation timestamp |

There is no separate admin and operator role in this MVP. The attendant performs the day-to-day actions through this single application role.

### `parking_floors`

Stores the facility's floors. `floor_number` is unique so the same floor number cannot be entered twice.

### `parking_slots`

Stores the physical parking spaces on each floor.

- `floor_id` references `parking_floors.floor_id`.
- `slot_number` identifies the slot within its floor. Add a composite unique constraint on `(floor_id, slot_number)`.
- `vehicle_type` describes which vehicle category the slot accepts.
- `status` represents whether the slot is available for allocation or unavailable (for example, maintenance).

Suggested status values: `AVAILABLE`, `UNAVAILABLE`. Occupancy should be derived from an active parking session rather than represented by a second independently mutable status. This avoids the slot row and session row disagreeing about whether a slot is occupied.

### `vehicles`

Stores vehicle identity, not customer identity.

- `registration_number` is unique and should be normalized consistently before storage (for example, uppercase and trimmed).
- `vehicle_type` is used when matching a vehicle to a compatible slot.
- No owner/customer table is required because customers do not have application accounts in this MVP.

### `parking_sessions`

Represents one continuous visit: vehicle entry, assigned slot, and eventual exit.

- `ticket_number` is unique and is printed on the entry slip.
- `vehicle_id`, `slot_id`, and `registered_by_user_id` are foreign keys.
- `entry_time` is recorded at entry; `exit_time` remains null until exit.
- `hourly_rate_snapshot` stores the rate applicable when the session begins. A later tariff change must not rewrite the price of an existing visit.
- `total_amount` is null until the exit fee is calculated.
- Suggested statuses: `ACTIVE`, `AWAITING_PAYMENT`, `COMPLETED`, and optionally `CANCELLED` for an explicitly handled erroneous entry.

### `payments`

Stores the payment record associated with a parking session.

- `session_id` is a foreign key and unique in the MVP, giving each session zero or one payment record.
- `amount` records the amount collected.
- `payment_method` can be `UPI` for the MVP.
- Suggested statuses: `PENDING`, `CONFIRMED`, `FAILED`.
- `paid_at` is null until the attendant confirms receipt.

A later gateway integration may require multiple payment attempts per session. At that point, remove the unique constraint on `session_id` and model payment attempts explicitly; do not add that complexity before it is needed.

### `parking_settings`

Stores the current facility tariff and grace period.

- `hourly_rate` is the current configured rate.
- `grace_period_minutes` is the configured grace period before a charge applies.

For a single-facility MVP, this can be a singleton row. Enforce that assumption in application logic or with a database design appropriate to the chosen SQL engine.

## 4. Important database constraints

The following rules should be enforced in the database wherever possible, with application-level validation providing helpful messages:

1. Primary keys on every table.
2. Foreign keys for all relationships shown in the ER diagram.
3. Unique `users.username`, `parking_floors.floor_number`, `vehicles.registration_number`, `parking_sessions.ticket_number`, and `payments.session_id`.
4. Unique `(parking_slots.floor_id, parking_slots.slot_number)`.
5. Check constraints for non-negative rates and amounts, valid grace-period values, and allowed status values.
6. A slot must not have more than one active session at a time, and a vehicle must not have more than one active session. Use partial unique indexes on `parking_sessions(slot_id)` and `parking_sessions(vehicle_id)` for `ACTIVE` rows.
7. A slot can only be allocated when its status is `AVAILABLE` and its vehicle type is compatible.
8. Do not delete floors or slots that are referenced by historical sessions. Prefer deactivation or an unavailable status.
9. Confirm payment and complete the session as one transaction; do not free the slot before payment confirmation succeeds.

The exact SQL syntax for partial indexes and check constraints depends on the database engine selected for implementation.

## 5. End-to-end application flow

### A. Admin sign-in

1. The attendant opens ParkWise and enters their username and password.
2. The application authenticates against `users`.
3. On success, the attendant can access the parking operations screen.

### B. Vehicle entry

1. The attendant enters the vehicle registration number and vehicle type.
2. The application normalizes the registration number and finds the vehicle record.
3. If the vehicle is new, create a `vehicles` record. If it already exists, verify/update its type only according to the application's chosen validation policy.
4. Find a slot that is available, not under maintenance, and compatible with the vehicle type. The attendant may select from the eligible slots.
5. Read the current tariff from `parking_settings`.
6. In one database transaction:
   - reserve/assign the selected slot by creating an active `parking_sessions` row;
   - store the current rate in `hourly_rate_snapshot`;
   - record `entry_time`, ticket number, vehicle, slot, and attendant;
   - rely on the active-session uniqueness rule to prevent concurrent double allocation.
7. Print or display the entry slip with ticket number, registration number, floor, slot, entry time, and hourly tariff.
8. The vehicle is now considered parked because an active session exists for its slot.

### C. Vehicle exit and fee calculation

1. The attendant enters the vehicle registration number (or scans/types the ticket number if that is added to the UI later).
2. The application finds the vehicle's active parking session. If there is no active session, show a clear error and do not create a payment.
3. Calculate elapsed time from `entry_time` to the current exit time.
4. Apply the configured grace period and the agreed billing rule using the session's `hourly_rate_snapshot`, not the latest global rate.
5. Store the calculated `exit_time` and `total_amount`, and move the session to `AWAITING_PAYMENT`.
6. Show the amount due on the attendant/customer-facing display.

**Billing policy to finalize before implementation:** the intended model is a time-proportional hourly rate, with the grace period applied first. For example, if the hourly rate is ₹60 and the billable duration is 80 minutes, the proportional charge is ₹80. Decide whether to round to paise, round up to the next billing unit, or use another explicit rule; do not leave rounding implicit.

### D. UPI payment and exit completion

1. The application displays the facility's UPI QR code or payment instructions.
2. The customer pays using their UPI app outside ParkWise.
3. The attendant verifies the payment using the facility's payment confirmation process.
4. The attendant confirms the payment in ParkWise.
5. In one database transaction:
   - mark the payment `CONFIRMED` and set `paid_at`;
   - mark the parking session `COMPLETED`;
   - make the slot eligible for allocation again (if availability is derived from active sessions, no separate occupied flag needs to be reset).
6. The vehicle exits and the session remains stored as historical data.

**Important:** a QR scan or customer assertion is not proof of payment. In the MVP, only the attendant's explicit confirmation completes the session. A future payment gateway should use verified server-side payment callbacks rather than trusting the browser.

### E. Slot maintenance

1. The attendant/admin selects a slot and marks it `UNAVAILABLE`.
2. The allocation process excludes that slot.
3. When maintenance is complete, the slot can be marked `AVAILABLE` again.
4. Do not allow a currently occupied slot to be marked available or removed without first resolving its active session.

### F. Floor and slot administration

The attendant/admin can add or deactivate floors and add, update, or mark slots unavailable. Historical sessions must remain valid, so prefer deactivation over destructive deletion when records already reference a floor or slot.

## 6. Fee calculation definition

For the initial implementation, use elapsed time in seconds and a proportional hourly rate:

`billable_seconds = max(0, elapsed_seconds - grace_period_seconds)`

`raw_fee = (billable_seconds / 3600) * hourly_rate_snapshot`

Then apply one explicitly selected rounding rule and store the final amount in `parking_sessions.total_amount`. Use a fixed-precision decimal type for currency; do not use floating-point storage for money.

The exact rounding policy is a product decision and must be consistent in the UI, application service, tests, and stored amount.

## 7. Suggested layered-architecture responsibility map

This is a conceptual guide; it does not prescribe a specific framework or folder structure.

| Layer | ParkWise responsibilities |
| --- | --- |
| Presentation | Sign-in, entry/exit forms, slot view, ticket output, amount display, payment confirmation UI |
| Application | Use cases such as RegisterVehicleEntry, CalculateParkingFee, ConfirmPayment, MarkSlotUnavailable |
| Domain | ParkingSession lifecycle, slot eligibility rules, billing policy, fee calculation, domain invariants |
| Infrastructure | SQL repositories, database transactions, password hashing adapter, ticket/printing adapter |

Keep database queries and framework-specific code out of the domain. Application use cases coordinate repositories and transactions; domain rules decide whether an operation is valid.

## 8. MVP acceptance checklist

- [ ] Admin can sign in.
- [ ] Floors and slots can be managed.
- [ ] Vehicle entry creates exactly one active session and assigns a compatible available slot.
- [ ] A slot cannot be assigned to two active sessions, including under concurrent requests.
- [ ] Entry slip contains the ticket and parking location details.
- [ ] Exit finds the active session and calculates the fee from the stored rate snapshot.
- [ ] The configured grace period and rounding policy are applied consistently.
- [ ] Payment remains pending until the attendant explicitly confirms it.
- [ ] Session completion and payment confirmation are atomic.
- [ ] A completed session remains in parking history and its slot becomes eligible again.
- [ ] Maintenance slots are excluded from allocation.

## 9. Deliberately out of scope

Customer accounts, reservations, multiple operator roles, automated UPI gateway integration, automatic number-plate recognition, sensors, barriers, notifications, multi-facility tenancy, and payment-attempt history are excluded from this MVP. Add them only when a concrete requirement justifies the added complexity.
