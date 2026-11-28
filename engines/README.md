# OpenCC 1.0.0 native libraries

This directory contains selected OpenCC runtime interfaces for Windows x64 CPU and CUDA and Apple Silicon Metal. MANIFEST.json records their SHA-256, native imports and original notices. SHA256SUMS.txt covers every other file. The manifest maps each included library to its exact file entries in the Windows and Mac catalogues for this release.

The production routes also require separately supplied engine libraries, operating system runtimes and models. These interfaces alone cannot perform inference. The frozen production resource catalogs define the complete runtime bindings.

OpenCC-owned code is licensed under Apache-2.0. The original license texts apply to their respective components. The library selection excludes implementation source, private SDK packages, compiler and vendor runtime binaries, and model weights.
