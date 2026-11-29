# OpenCC installer

Windows x64 and Apple Silicon each use one OpenCC installer. It locates installed AutoSubs and Subtitle Edit applications and adds the [OpenCC toolbar entry](../buzz-local/) to detected compatible Buzz installations. Subtitle Edit 5.5.0 beta14 is opt-in. Install the host application from its publisher before running setup.

- Windows uses [WindowsNormalSetupUnified.nsi](windows/WindowsNormalSetupUnified.nsi) and the PowerShell transaction code in [windows/package](windows/package/).
- macOS uses [Installer.m](macos/Installer.m) and the host adapters in the main macOS source tree. The Subtitle Edit adapter tool uses the already installed app as its input. The installer carries the OpenCC adapter and bootstrap.
- [Packaging inputs](../../PACKAGING-INPUTS.json) identifies the current engineering candidates and the frozen benchmark replay inputs.
