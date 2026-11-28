# Subtitle Edit integration notices

Install Subtitle Edit from its publisher before adding OpenCC. The OpenCC installer supplies the adapter, bootstrap and patch tool for the installed application on Windows and Apple Silicon. The versions below identify the original apps used for integration and restoration testing. Each pinned source tag publishes identical [MIT license text](../SubtitleEdit-LICENSE-reference).

| Subtitle Edit version | Pinned application source |
| --- | --- |
| 5.1.0 | [38f1dd4bac6c](https://github.com/SubtitleEdit/subtitleedit/tree/38f1dd4bac6c70bdf1f2d1bb5952aa414c6cb777) |
| 5.2.0 | [d8e3b8b41e85](https://github.com/SubtitleEdit/subtitleedit/tree/d8e3b8b41e856a896c541ce7e59b490a99c21196) |
| 5.3.0 | [89f14c8273ca](https://github.com/SubtitleEdit/subtitleedit/tree/89f14c8273cac44bae33a613d3adf4a6efe6b3ad) |
| 5.4.0 | [57273b24c6a1](https://github.com/SubtitleEdit/subtitleedit/tree/57273b24c6a107eef8d2ec995bb6ea01f351434f) |
| 5.5.0-beta14 | [5877c63283f5](https://github.com/SubtitleEdit/subtitleedit/tree/5877c63283f5648e38fa8c9c4da010a59eb29da4) |

The [NuGet dependency inventory](NUGET-DEPENDENCIES.tsv) records 167 publisher package declarations from the five examined original host manifests, including five runtime pack versions. It also lists 15 identities for the host's application projects. Official NuGet payloads for seven selected libraries matched all 20 corresponding members of the examined original applications.

| Component | Publisher notice and source |
| --- | --- |
| FFmpeg.AutoGen 9.0.1.1 | [Packaged MIT notice](FFmpeg.AutoGen.9.0.1.1.1-LICENSE.txt) · [Pinned source](https://github.com/Ruslan-B/FFmpeg.AutoGen/tree/7ec3390be7216bd1f8482b824f90c27cb601cd89) |
| Svg.Custom 5.1.1 | [MS-PL](https://licenses.nuget.org/MS-PL) · [Pinned source](https://github.com/wieslawsoltes/Svg.Skia/tree/3261e036769d0deba1f621265c7ab7000e3ce470) |
| TagLibSharp 2.3.0 | [LGPL-2.1-only](https://www.gnu.org/licenses/old-licenses/lgpl-2.1.en.html) · [Publisher package](https://www.nuget.org/packages/TagLibSharp/2.3.0) · [Tagged source](https://github.com/mono/taglib-sharp/tree/b5ae84f2e84087bf160bb0471420200dd2b5d809) |
| UTF.Unknown 2.6.0, 2.7.0, 2.8.0 | [MPL 1.1](https://www.mozilla.org/en-US/MPL/1.1/) · [2.6.0 source](https://github.com/CharsetDetector/UTF-unknown/tree/7e69ebbdd6ef96a3625fcaf39df42429b8eb0463) · [2.7.0 source](https://github.com/CharsetDetector/UTF-unknown/tree/fd4c6fab634ef3783f8b5cb88e9ae9b2cc295ad5) · [2.8.0 source](https://github.com/CharsetDetector/UTF-unknown/tree/4654fbf0cdb47705e74a2c74bae20d486eb23fa8) |
| WeCantSpell.Hunspell 7.0.1 | [Packaged publisher notice](WeCantSpell.Hunspell.7.0.1.1-license.txt) · [Pinned source](https://github.com/aarondandy/WeCantSpell.Hunspell/tree/ab5709d95b2d23541984d22baa0ab2d1e783582f) |

## Rebuilding the upstream Apple Silicon host

The five examined Subtitle Edit single-file executables embed TagLibSharp. The pinned sources above can build a separate copy of each original host against a modified TagLibSharp library. The following upstream build sequence was verified with .NET SDK 10.0.301.

1. In the pinned TagLibSharp checkout, build the replacement assembly.

   ```sh
   dotnet build src/TaglibSharp/TaglibSharp.csproj -c Release -f netstandard2.0 -p:LibTargetFrameworks=netstandard2.0 -p:GeneratePackageOnBuild=false -o replacement
   ```

2. In the pinned Subtitle Edit checkout, replace the `TagLibSharp` package reference in `src/ui/UI.csproj` with this local assembly reference.

   ```xml
   <Reference Include="TagLibSharp" HintPath="$(OpenCCTagLibReplacement)" Private="true" />
   ```

3. Publish Subtitle Edit as a directory so the replacement library remains a separate file. Substitute the absolute path to the DLL from step 1.

   ```sh
   dotnet publish src/ui/UI.csproj -c Release -r osx-arm64 --self-contained true -p:PublishSingleFile=false -p:RestoreLockedMode=false -p:OpenCCTagLibReplacement="/path/to/replacement/TagLibSharp.dll" -o publish-arm64
   ```

Each of the five cross-builds on Windows produced an ARM64 launcher and a separate `TagLibSharp.dll` byte-identical to its replacement. The exercise verified the upstream rebuild outputs.
