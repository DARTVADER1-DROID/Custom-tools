# ParkWise — Tauri Desktop Scaffold

ParkWise is scaffolded as a Tauri v2 desktop application.

## Stack

- Desktop shell: Tauri v2 / Rust
- Frontend: vanilla HTML, CSS, and JavaScript
- Frontend tooling: Vite
- Local database: SQLite
- Database integration dependency: `tauri-plugin-sql` with the SQLite feature

## Project layout

```text
.
├── index.html
├── src/
│   ├── main.js
│   └── styles.css
├── src-tauri/
│   ├── capabilities/
│   │   └── default.json
│   ├── src/
│   │   ├── lib.rs
│   │   └── main.rs
│   ├── data/
│   │   └── parkwise.db
│   ├── Cargo.toml
│   ├── build.rs
│   └── tauri.conf.json
├── package.json
└── vite.config.js
```

## Local development prerequisites

Install Node.js (LTS), Rust (stable), and the platform-specific Tauri v2 prerequisites.

Install frontend dependencies:

```sh
npm install
```

Run the desktop application:

```sh
npm run tauri dev
```

Create a production build:

```sh
npm run tauri build
```

## SQLite

The SQLite plugin dependency and its default capability permission are declared. The database file is an empty placeholder; database connection, schema creation/migrations, and application queries are intentionally not implemented.

The Rust source files and frontend HTML/CSS/JavaScript files are intentionally empty for the project owner to implement.

## Current scope

This commit is infrastructure scaffolding only. It does not implement the ParkWise UI, business logic, database schema, authentication, or parking workflows. The database design remains documented under `docs/parkwise/README.md`.
