# Decisions for the OpenCC 1.0.0 repository

- **Root source license.** OpenCC's own source code uses [Apache-2.0](LICENSE), as confirmed by the project owner on 2026-11-26. Retain applicable contributor and upstream notices for files included in the public tree.
- **Precompiled inference libraries.** The public Git tree carries OpenCC application and integration source and eligible compiled inference libraries. Keep engine implementation and private SDK source in the internal source archive. Record exact binary SHA-256, applicable notices, and any corresponding-source requirements for each distributed component.
- **Host applications.** Users install their host applications and host-specific dependencies independently. The packaging scope is limited to OpenCC adapters and dependencies used by OpenCC. Previous bundled-host experiments stay outside the release assets.
- **Model redistribution.** Confirm each first-use checkpoint and mirror, including MMS noncommercial terms and Gemma distribution conditions, for the intended project use.
- **Downloaded-app startup.** Verify the exact downloaded DMG in Finder with the system's normal authorization flow. The asset plan records local startup and security assessments separately. Normal system password authorization is acceptable.
