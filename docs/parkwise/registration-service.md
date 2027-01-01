# ParkWise Registration Service

## 1. Purpose and scope

The registration service creates a ParkWise operator login identity in the shared facility database. Each account identifies the attendant responsible for actions; it does **not** create a separate parking-data partition. Parking sessions and payments remain shared facility records, with operator attribution stored through the user foreign key.

This document describes the implementation currently present in `src-tauri`. It documents the registration use case only; it is not a specification for login, session management, or authorization.

## 2. Implementation map

| Responsibility | File | What it does |
| --- | --- | --- |
| Registration orchestration | `src-tauri/src/services/registration_service.rs` | Coordinates validation, hashing, persistence, and safe result creation. |
| Registration rules | `src-tauri/src/domain/rules/operator_registration_rules.rs` | Normalizes usernames and validates username/password policy. |
| Public identity and persistence input | `src-tauri/src/models/operator.rs` | Defines `Operator` and `NewOperator`. |
| Persistence contract | `src-tauri/src/repository/interfaces/operator_repository.rs` | Defines the repository operation required by registration. |
| SQLite adapter | `src-tauri/src/repository/implementations/sqlite_operator_repository.rs` | Inserts the new user and translates duplicate-username constraint errors. |
| Password-hashing contract | `src-tauri/src/security/interfaces/password_hasher.rs` | Abstracts password hashing from the service. |
| Argon2id adapter | `src-tauri/src/security/implementations/argon2_password_hasher.rs` | Produces salted Argon2id password hashes. |
| Registration errors | `src-tauri/src/errors/registration_error.rs` | Defines registration failures and safe presentation messages. |
| Persistence errors | `src-tauri/src/errors/repository_error.rs` | Represents database and duplicate-username failures. |
| Hashing errors | `src-tauri/src/errors/password_error.rs` | Represents Argon2 configuration and hashing failures. |
| Database setup | `src-tauri/src/database.rs` | Configures SQLite and creates the `users` table. |
| Integration tests | `src-tauri/tests/registration_tests.rs` | Exercises service behavior, edge cases, SQLite persistence, and hashing. |

## 3. Registration flow

The service exposes this synchronous operation:

```rust
register(&self, username: &str, password: &str)
    -> Result<Operator, RegistrationError>
```

The service owns two dependencies supplied at construction:
- an implementation of `OperatorRepository`;
- an implementation of `PasswordHasher`.

The generic contracts allow the orchestration to be tested with deterministic test doubles and to use concrete SQLite/Argon2 implementations in the application.

### Sequence

```mermaid
sequenceDiagram
    actor UI as Presentation
    participant S as RegistrationService
    participant R as RegistrationRules
    participant H as PasswordHasher
    participant DB as OperatorRepository
    UI->>S: register(username, password)
    S->>R: normalize_username(username)
    R-->>S: normalized username / validation error
    S->>R: validate_password(password)
    R-->>S: valid / validation error
    S->>H: hash(password)
    H-->>S: encoded password hash / hashing error
    S->>DB: create(NewOperator)
    DB-->>S: user_id / repository error
    S-->>UI: Operator(user_id, username) / RegistrationError
```

The order is intentional:
1. Normalize and validate the username.
2. Validate the password.
3. Hash the password.
4. Persist the normalized username and encoded hash.
5. Return the safe operator identity.

Invalid input is rejected before password hashing or database access. The plaintext password is never included in `NewOperator` or the returned `Operator`.

## 4. Domain validation rules

### Username

The current implementation applies these rules in order:

1. Trim leading and trailing whitespace.
2. Reject an empty result.
3. Require a length from **3 through 30 characters**, inclusive.
4. Permit only ASCII letters, digits, underscore (`_`), and hyphen (`-`).
5. Convert the accepted value to lowercase.

Examples:

| Input | Result |
| --- | --- |
| `"  Balaji_01  "` | `"balaji_01"` |
| `"ABC-123"` | `"abc-123"` |
| `"ab"` | Rejected: too short |
| `"user.name"` | Rejected: unsupported character |
| `"josé"` | Rejected: non-ASCII character |

Normalization happens before persistence, so the service stores the normalized value rather than the original input.

### Password

The current policy is based on character count:

- Empty passwords are rejected.
- Minimum length: **12 characters**.
- Maximum length: **128 characters**, inclusive.
- The password is otherwise passed unchanged to the hasher.

There is currently no additional composition rule requiring uppercase letters, digits, or symbols. The validator does not trim the password; leading/trailing whitespace is part of the supplied password.

## 5. Password storage

The service depends on the `PasswordHasher` interface rather than directly constructing Argon2. The current production implementation is `Argon2PasswordHasher`.

Its configured parameters are:

| Parameter | Value |
| --- | --- |
| Algorithm | Argon2id |
| Version | 19 (0x13) |
| Memory cost | 19 × 1024 KiB (19 MiB) |
| Iterations | 2 |
| Parallelism | 1 |
| Salt | Fresh random salt generated with `OsRng` for each hash |

The hasher returns the encoded password-hash string, including the algorithm parameters and salt. The repository stores this string in `users.password_hash`.

A password hash is not reversible encryption. Authentication must verify a submitted password against the stored encoded hash using a password-verifier operation; registration itself does not implement login or password verification.

## 6. Persistence and uniqueness

The repository contract is deliberately small:

```rust
pub trait OperatorRepository {
    fn create(&self, operator: &NewOperator)
        -> Result<i64, RepositoryError>;
}
```

The SQLite implementation inserts into:

```sql
INSERT INTO users (username, password_hash)
VALUES (?1, ?2)
```

It returns SQLite's last inserted row ID as `user_id`.

The database initialization currently creates this table:

```sql
CREATE TABLE IF NOT EXISTS users (
    user_id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT NOT NULL COLLATE NOCASE UNIQUE,
    password_hash TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
```

Two protections work together:
- The service lowercases normalized usernames before insert.
- SQLite's `UNIQUE` constraint with `COLLATE NOCASE` provides a persistence-level duplicate check, including case-insensitive duplicates.

The repository maps SQLite's unique-constraint failure to `RepositoryError::DuplicateUsername`. The service maps that to `RegistrationError::UsernameAlreadyExists`. Other persistence failures become `RegistrationError::RepositoryFailure`.

## 7. Result and error handling

### Successful result

The service returns:

```rust
pub struct Operator {
    pub user_id: i64,
    pub username: String,
}
```

This is the safe identity model. It intentionally does not contain the password or password hash. It is serializable for use at the application boundary.

The internal persistence input is separate:

```rust
pub struct NewOperator {
    pub username: String,
    pub password_hash: String,
}
```

### Error mapping

| Failure | Service error | Safe presentation message |
| --- | --- | --- |
| Empty username | `EmptyUsername` | Username cannot be empty. |
| Username outside 3–30 characters | `InvalidUsernameLength` | Username must contain between 3 and 30 characters. |
| Unsupported username character | `InvalidUsernameCharacters` | Username contains unsupported characters. |
| Empty password | `EmptyPassword` | Password cannot be empty. |
| Password shorter than 12 characters | `WeakPassword` | Password must contain at least 12 characters. |
| Password longer than 128 characters | `PasswordTooLong` | Password must not exceed 128 characters. |
| Username already exists | `UsernameAlreadyExists` | This username is already registered. |
| Hashing failure | `PasswordHashFailure` | Registration could not be completed. Please try again. |
| Other database failure | `RepositoryFailure` | Registration could not be completed. Please try again. |

Use `RegistrationError::user_message()` for user-facing text. Keep underlying error details for diagnostics rather than exposing database or hashing internals to the UI.

## 8. Database initialization

`initialize_database` currently:
- sets a five-second SQLite busy timeout;
- enables foreign-key enforcement on the connection;
- enables write-ahead logging;
- creates the `users` table if it does not exist.

This setup function returns a typed repository error if connection configuration or schema creation fails. It does not currently provide a versioned migration framework.

## 9. Tests

The registration test suite is in `src-tauri/tests/registration_tests.rs`. It covers the service boundary with recording/failing test doubles and exercises real SQLite and Argon2 behavior where appropriate.

The cases include:
- username trimming, lowercase normalization, allowed/invalid characters, ASCII-only policy, and minimum/maximum length boundaries;
- empty, short, minimum-length, maximum-length, and over-limit password cases, including unusual input cases;
- successful service registration and the returned safe identity;
- duplicate username, repository failure, and hashing failure mapping;
- call ordering, including rejection before hashing or persistence;
- SQLite insertion, persisted values, case-insensitive duplicate prevention, and missing-table failure;
- Argon2id encoded hashes, fresh salts, successful verification, and rejection of a different password;
- ensuring the returned identity does not expose password material.

Run the focused integration suite:

```bash
cargo test --manifest-path src-tauri/Cargo.toml --test registration_tests
```

Run all Rust tests:

```bash
cargo test --manifest-path src-tauri/Cargo.toml
```

The GitHub Actions workflow `.github/workflows/parkwise-rust-tests.yml` runs the focused registration suite followed by the complete Rust test suite.

## 10. Current boundaries and follow-up considerations

The current registration service is a use-case component, not the complete account-security system. The following concerns are outside its present implementation and should not be assumed to exist:

- **Registration authorization/bootstrap:** the service does not decide who is allowed to create accounts, whether the first account is a bootstrap account, or whether registration is restricted to an authenticated operator. The application boundary must enforce the chosen account-creation policy before exposing registration.
- **Login and authentication state:** no login, password-verification service, session/token lifecycle, or authenticated-user context is implemented by this registration service.
- **Operator lifecycle:** account deactivation, password reset/change, and audit history are not handled here.
- **Concurrency and connection ownership:** the SQLite repository borrows a `rusqlite::Connection`. The application must manage connection lifetime and safe access. Database uniqueness remains the final protection against duplicate usernames under concurrent registration attempts.
- **Application integration:** this service is synchronous. If called from an asynchronous Tauri command, expensive password hashing should not block the async runtime; use an appropriate blocking execution boundary.
- **Migration strategy:** schema evolution should move to versioned migrations as the database grows.

These are explicit integration boundaries, not claims that the registration service already implements those features.
