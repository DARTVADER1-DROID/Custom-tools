# ParkWise release checklist

## Release scope
First desktop MVP release candidate (0.1.x). Packaging targets are Windows NSIS and Linux Debian/AppImage. macOS is not included.

## Before tagging
- [ ] Full CI passes: Angular build, Rust tests, formatting, and Clippy.
- [ ] Build and launch on a clean Windows machine.
- [ ] Build and launch on a supported Linux desktop.
- [ ] Smoke-test operator access, floor/slot setup, availability, check-in, ticket printing, checkout, UPI confirmation, and zero-payment checkout.
- [ ] Verify existing database migration without losing users, facilities, vehicles, sessions, or payments.
- [ ] Test SQLite backup and restore before using real parking data.
- [ ] Verify installer, app-data location, and uninstall behaviour.
- [ ] Train operators that UPI is manually verified; no bank/provider integration exists.
- [ ] Confirm tariff policy: grace is deducted first, then remaining billable time rounds up to a whole hour.

## Draft release procedure
1. Update version consistently in package.json, src-tauri/Cargo.toml, and src-tauri/tauri.conf.json.
2. Push the reviewed release commit.
3. Create and push a tag such as v0.1.0-rc.1.
4. ParkWise Release Builds creates Windows and Linux installers and attaches them to a draft prerelease.
5. Install each artifact on a clean machine and complete smoke tests before publishing the draft.

## Known limitations
- UPI verification is manual.
- Database backup/restore is not yet an in-app feature.
- Automated UI/end-to-end tests and macOS packaging are not included.
- CI packaging does not replace real-device installation and smoke testing.
