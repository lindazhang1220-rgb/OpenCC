# Build the OpenCC 2.0.0 application

The public tree contains the desktop application and host integration code. For inference use the precompiled libraries and the packaged runtime. The private inference source, complete Worker toolchain, and signing material are not part of the public build. The following older baseline notes describe the original source snapshot.

# Build the OpenCC 1.0.0 UI components

This staging tree binds its file inventory to the sealed 1.0.0 source ZIP in SOURCE-BASELINE.json. It contains the independent Windows and macOS UI source, selected host adapters and installation logic. OpenCC's own source code uses the [Apache License, Version 2.0](LICENSE). A complete installer build also needs the platform dependencies in PACKAGING-INPUTS.json.

The Git checkout preserves the checked-in bytes of generated
assets and other release inputs. Cloning and extracting a source archive use the same inputs.

## UI build

Install Node.js 24.14.1 and Cargo for your platform. Windows native builds use Rust 1.98.1 on x64 with MSVC and the Windows SDK. macOS native builds use Rust 1.90.0 on Apple Silicon with Xcode command-line tools. Run from the checkout root.

```sh
npm ci --no-audit --no-fund
node build/current.mjs --component list
node build/current.mjs --component windows-ui --execute
node build/current.mjs --component macos-ui --execute
```

Run the native command for the current platform. Add `--web-only` to compile either platform's frontend on the same machine. Without `--execute` the script prints its command plan. Native output uses Cargo's standard `target/release` location under the selected `src-tauri` directory, unless `CARGO_TARGET_DIR` is configured. The portable entry builds the original UI pipeline without replacing or inventing worker identities. The result is an integration component that still depends on its qualified worker, host IPC and resources.

The CI workflow builds the native UI on each matching platform with locked inputs and read-only permissions. Installer assembly, tests that launch original hosts, benchmark workloads, publish actions and signing are outside the workflow. See [integration sources](integrations/README.md) for the host adapters.

## Stem separation worker

Build and test the isolated worker on the target Windows x64 or Apple Silicon host.

~~~sh
cargo test --locked --manifest-path integrations/stem-separation/worker/Cargo.toml
cargo build --release --locked --manifest-path integrations/stem-separation/worker/Cargo.toml
~~~

The worker reads one JSON job file. OpenCC should supply the verified, local path after either choosing a local file or downloading a supported URL. The job also names the installed resource root, the versioned separation manifest and its SHA-256, the managed FFmpeg path, the zero-based audio stream, the chosen model and stems, and a fresh output directory. Optional `clipStartMs` and `clipEndMs` bound the selected audio.

The worker checks engine, dependency, configuration, and weight hashes and publishes `stems.json` with the WAV files after all outputs pass format and length checks. See the [job request and result structures](integrations/stem-separation/worker/src/main.rs). Native engine libraries and weights come from the independently versioned runtime bundle.


When the installer supplies a LavaSR profile, the stem runtime descriptor includes `enhancement` with the native bundle filename, its SHA-256 and the exact companion runtime files and their SHA-256 values. A job that requests enhancement passes this profile to the worker. The worker enhances the already grouped tracks in an isolated CPU process, verifies the 48 kHz WAVs and publishes them as a set. If the process fails, the original set remains available for explicit confirmation.

## AutoSubs bridge build check

After installing the locked JavaScript dependencies, verify the AutoSubs startup scripts with the commands below. Use any supported AutoSubs version from 3.8.0, 3.9.0, 3.10.0, 3.10.1 or 3.11.0. CI checks all five versions on both platforms.

```sh
node windows/shared/bridge/build-bootstrap.cjs 3.8.0 --check
node macos/shared/bridge/build-mac-bootstrap.cjs 3.8.0 --check
```

The Windows builder selects the shipped document adapter source for each host version. It verifies the JavaScript bundle and the generated header used by the native adapter. The macOS builder verifies the packaged JavaScript. These checks run without an installed host or a model download.

## Prebuilt inference libraries

Build the OpenCC interface and host integrations from this tree. The inference runtime uses precompiled libraries and pinned binary dependencies for Windows x64 CPU, Windows x64 NVIDIA CUDA and Apple Silicon Metal. Match each library to the release processing profile, architecture, catalog and SHA-256. See the [precompiled library manifest](INFERENCE-LIBRARIES.json). Check the [runtime fingerprints](PACKAGED-RUNTIME-FINGERPRINTS.tsv), [third-party notices](THIRD_PARTY_NOTICES.md) and [packaging inputs](PACKAGING-INPUTS.json).

## Installer assembly

The [unified installer source directory](integrations/unified-installer/) contains the platform setup sources. Read the [assembly overview](integrations/unified-installer/README.md) before using packaged inputs.

The sealed release's original canonical driver is `build/current.mjs` in the **full** source archive. It plans or builds the UI, the respective SE adapter, TaskHost, worker, host proxies, installer and platform packaging components. Assembly needs the verified OpenCC Core, the platform runtime and the host adapter tools. Install the host separately for integration testing. Setup verifies the installed host locally before changing it. The [Buzz connection](integrations/buzz-local/) and [Mac Subtitle Edit patcher](macos/se-backend/SE51-Patcher/) are built with the .NET 10 SDK. Publishing this tree or successfully building the UI does not establish a complete clean installer rebuild.

The local audit retains the exact baseline for sensitive material and makes no compiler/signing reproducibility claim. The [packaging manifest](PACKAGING-INPUTS.json) records the engineering installer candidates under engineeringCandidates. The platforms and runtimeCatalogs entries pin the frozen packages used by the [benchmark replay](docs/benchmarks.md). The [Mac integration build](integrations/unified-installer/macos/BUILD-STOCK-BUZZ.md) assembles the current installer layer from verified platform inputs.

### Test the Apple Silicon download

Verify the DMG and run the [macOS distribution check](build/check-macos-distribution.sh) on the OpenCC app in the mounted image before handing it to QA.

```sh
shasum -a 256 OpenCC-1.0.0-macOS-arm64.dmg
hdiutil verify OpenCC-1.0.0-macOS-arm64.dmg
sh build/check-macos-distribution.sh "/Volumes/OpenCC/OpenCC.app"
```

The app check records the executable digest, bundle integrity and macOS distribution policy. macOS can report a policy rejection for an intact ad-hoc-signed app. For the download test, save the DMG in a browser and compare its SHA-256 with the release checksum. Mount it in Finder with its original download marker and open the app from the mounted image. Complete any ordinary macOS authorization and verify that the interactive OpenCC installer window appears. Record the window and the system assessment separately against the downloaded DMG's digest.
