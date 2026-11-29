# Rebuild the Mac stock Buzz integration layer

Build this package on Apple Silicon macOS with Node.js 24 and the Xcode command-line tools.

Use the frozen OpenCC base DMG with SHA-256 `d1aa53fb571a5206cb2fe0ac8639a79906461095a86f8101e28df8d62e253d21` and the signed OpenCC native window with SHA-256 `fb4536fd03d6aec780d77dd0c583a688ed7d51d01291a8bdbdca77fc40ea87c3`. The installer source directory contains `Installer.m`, `BuzzConnection.mjs`, `MacBuzzRuntime.mjs`, `StockBuzzPlugin.mjs` and `plugin.py` from the 15-file Mac integration source commit.

```sh
node Seal-MacStockBuzz.mjs \
  "/path/to/base.dmg" \
  "/path/to/OpenCC-arm64-signed-ui" \
  "/path/to/installer-source" \
  "/path/to/new/OpenCC-1.0.0-macOS-arm64.dmg"
```

The command packages the five source files, builds the installer launcher, reuses the base DMG's verified OpenCC runtime files, and signs the resulting app. The mounted image is verified again before the new DMG is copied to the output path. The signed private runtime carries OpenCC's UI, Worker and TaskHost. Install stock Buzz from its publisher for desktop verification.

This integration rebuild was exercised on Apple Silicon macOS, including strict signature verification, stock-plugin installation and restoration in an isolated directory, and TaskHost resource preparation. The complete native dependency and installer build starts before these pinned inputs.
