# OpenCC installer

Windows x64 and Apple Silicon each use one OpenCC installer. It locates installed AutoSubs, Subtitle Edit and Buzz. Setup adds the [OpenCC toolbar entry](../buzz-local/) to Buzz 1.4.5 and provides the [local connection](../buzz-local/#buzz-143144-local-connection) for Buzz 1.4.3–1.4.4. Subtitle Edit 5.5.0 beta14 appears as a compatibility preview. Install your host application from its publisher before running setup.

- Windows uses [WindowsNormalSetupUnified.nsi](windows/WindowsNormalSetupUnified.nsi) and the PowerShell transaction code in [windows/package](windows/package/).
- macOS uses [Installer.m](macos/Installer.m) and the host adapters in the main macOS source tree. The Subtitle Edit adapter tool uses the already installed app as its input. The installer carries the OpenCC adapter and bootstrap.
- [Packaging inputs](../../PACKAGING-INPUTS.json) identifies the current engineering candidates and the frozen benchmark replay inputs.
