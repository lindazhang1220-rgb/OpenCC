# Audacity stem receiver

The receiver is an Audacity scripting module built against the Audacity release it is installed with. The receiver source targets Audacity 3.7.7. OpenCC 1.3.0 also recognizes the verified stock Audacity 3.7.9 builds on Windows x64 and Apple Silicon. It enumerates live projects and resolves each import against the exact project selected in OpenCC. It uses Audacity's native LOF importer to add separate tracks at the source timestamp. Audacity's ordinary Save Project command stores the result in the AUP3 file.

Apply the module with python integrations/audacity/prepare-source.py /path/to/audacity-source, then configure Audacity according to the upstream build instructions and build the mod-opencc-stems target. Use the same release build level and target architecture as the host. Test module loading with Audacity's module settings. The shipping installer should detect compatible host builds and add the approved module only after the host is closed.

[Audacity 3.7.7 source](https://github.com/audacity/audacity/tree/Audacity-3.7.7) · [Audacity build instructions](https://github.com/audacity/audacity/blob/Audacity-3.7.7/BUILDING.md) · [LOF import](https://manual.audacityteam.org/man/lof_files.html)
