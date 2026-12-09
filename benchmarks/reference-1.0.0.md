# Historical OpenCC 1.0.0 measurements

These frozen tables preserve the inputs to the original release checks. [Current results and scope](../docs/benchmarks.md)

| Model | Compared with | Original RTF | OpenCC RTF | Speedup | Less inference time |
| --- | --- | ---: | ---: | ---: | ---: |
| Qwen3-ASR 1.7B | audio.cpp | 0.373154 | 0.108864 | **3.43×** | 70.83% |
| GigaAM v3 | transcribe.cpp | 0.035065 | 0.011162 | **3.14×** | 68.17% |
| Orukeet | NeMo-Speech.cpp | 0.044012 | 0.015038 | **2.93×** | 65.83% |
| Qwen3-ASR 0.6B | audio.cpp | 0.232670 | 0.080140 | **2.90×** | 65.56% |
| Whisper large-v3-turbo | whisper.cpp | 0.329879 | 0.118263 | **2.79×** | 64.15% |
| Fun-ASR-Nano | audio.cpp | 0.244341 | 0.089762 | **2.72×** | 63.26% |
| Parakeet TDT 0.6B v3 | audio.cpp | 0.047193 | 0.017946 | **2.63×** | 61.97% |

| Model | Compared with | Original RTF | OpenCC RTF | Speedup | Less inference time |
| --- | --- | ---: | ---: | ---: | ---: |
| Cohere general | transcribe.cpp | 0.119428 | 0.049544 | **2.41×** | 58.52% |
| Canary 1B v2 | transcribe.cpp | 0.071845 | 0.036601 | **1.96×** | 49.06% |
| SenseVoice-Small | audio.cpp | 0.020381 | 0.010436 | **1.95×** | 48.80% |
| Cohere Arabic | transcribe.cpp | 0.130701 | 0.069014 | **1.89×** | 47.20% |
| Whisper large-v3 | whisper.cpp | 0.490913 | 0.433908 | **1.13×** | 11.61% |
| Index-Translate 9B | llama.cpp | 0.928841 | 0.519266 | **1.79×** | 44.10% |
| HY-MT2 7B | llama.cpp | 1.223741 | 0.833086 | **1.47×** | 31.92% |
| HY-MT2 1.8B | llama.cpp | 0.201076 | 0.155043 | **1.30×** | 22.89% |
| Index-Translate 2B | llama.cpp | 0.224440 | 0.175348 | **1.28×** | 21.87% |

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| Canary 1B v2 | CPU | `asr-remaining-app1.canary` | transcribe.cpp | 0.071845 | 0.036601 | +49.06% | Native ASR call |
| Cohere Arabic | CPU | `compare20.v2.cohere-arabic` | transcribe.cpp | 0.130701 | 0.069014 | +47.20% | Native ASR call |
| Cohere general | CPU | `asr-remaining-app1.cohere_general` | transcribe.cpp | 0.119428 | 0.049544 | +58.52% | Native ASR call |
| Fun-ASR-Nano | CPU | `asr-remaining-app1.funasr` | audio.cpp | 0.244341 | 0.089762 | +63.26% | First native ASR call |
| GigaAM v3 | CPU | `compare20.v2.gigaam-v3` | transcribe.cpp | 0.035065 | 0.011162 | +68.17% | Native ASR call |
| Orukeet | CPU | `orukeet-timing-v1.orukeet` | NeMo-Speech.cpp | 0.044012 | 0.015038 | +65.83% | Native ASR call |
| Parakeet TDT 0.6B v3 | CPU | `asr-remaining-app1.parakeet` | audio.cpp | 0.047193 | 0.017946 | +61.97% | One native ASR call per engine on identical audio and weights |
| Qwen3-ASR 0.6B | CPU | `qwen-placement-v2.qwen06` | audio.cpp | 0.232670 | 0.080140 | +65.56% | Native ASR call |
| Qwen3-ASR 1.7B | CPU | `qwen17-language-v1.qwen17` | audio.cpp | 0.373154 | 0.108864 | +70.83% | Native ASR call |
| SenseVoice-Small | CPU | `asr-remaining-app1.sensevoice` | audio.cpp | 0.020381 | 0.010436 | +48.80% | First native ASR call |
| Whisper large-v3 | CPU | `incomplete.windows-cpu.large-v3.a461cc4b935d1394` | whisper.cpp | 0.490913 | 0.433908 | +11.61% | Native ASR call |
| Whisper large-v3-turbo | CPU | `whisper-app1.large-v3-turbo` | whisper.cpp | 0.329879 | 0.118263 | +64.15% | Native ASR call |

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| HY-MT2 1.8B | CPU | `mt-app2.photon.hy1.8b` | llama.cpp | 0.201076 | 0.155043 | +22.89% | Native translation call |
| HY-MT2 7B | CPU | `mt-app1.compatibility.hy7b` | llama.cpp | 1.223741 | 0.833086 | +31.92% | First native translation, including context creation |
| Index-Translate 2B | CPU | `mt-app2.photon.index2b` | llama.cpp | 0.224440 | 0.175348 | +21.87% | Native translation on loaded models |
| Index-Translate 9B | CPU | `mt-app2.photon.index9b` | llama.cpp | 0.928841 | 0.519266 | +44.10% | Native translation call |

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| Canary 1B v2 | GPU (CUDA) | `incomplete.windows-gpu.canary.ed8dd776c4790e22` | transcribe.cpp | 0.039590 | 0.036204 | +8.55% | 7 matched native ASR windows |
| Cohere Arabic | GPU (CUDA) | `incomplete.windows-gpu.cohere-arabic.02bd1179c0c43fe2.rtx4090-cuda-graph` | transcribe.cpp | 0.035426 | 0.030915 | +12.73% | One native ASR call on RTX 4090, with alignment measured separately |
| Cohere general | GPU (CUDA) | `incomplete.windows-gpu.cohere.f4bdb0e34926048c` | transcribe.cpp | 0.047290 | 0.044132 | +6.68% | 7 matched native ASR windows |
| GigaAM v3 | GPU (CUDA) | `incomplete.windows-gpu.gigaam-v3.fd972428f1280cd8` | transcribe.cpp | 0.012904 | 0.012486 | +3.24% | Native ASR call |
| Orukeet | GPU (CUDA) | `incomplete.windows-gpu.orukeet.4dc35491061e4141.rtx4090-cuda-shared-frontend` | NeMo-Speech.cpp | 0.012909 | 0.012871 | +0.30% | One native offline ASR call per engine, English word timestamps on the RTX 4090 |
| Parakeet TDT 0.6B v3 | GPU (CUDA) | `windows-x86_64.cuda.parakeet-t372.df9dc3680e5162e6.rtx4090-sparse-mel` | transcribe.cpp | 0.014157 | 0.013165 | +7.00% | One native CUDA ASR call per engine, automatic language on the RTX 4090 |
| Qwen3-ASR 0.6B | GPU (CUDA) | `incomplete.windows-gpu.qwen06.a733487122733c0d` | audio.cpp | 0.024240 | 0.022766 | +6.08% | Native ASR call |
| Qwen3-ASR 1.7B | GPU (CUDA) | `incomplete.windows-gpu.qwen17.729ac75ea63bc6b9` | audio.cpp | 0.031730 | 0.028730 | +9.46% | Native ASR call |
| Whisper large-v3 | GPU (CUDA) | `incomplete.windows-gpu.large-v3.a9e5a231be2e5b4e` | whisper.cpp | 0.047902 | 0.047053 | +1.77% | Native ASR call |
| Whisper large-v3-turbo | GPU (CUDA) | `incomplete.windows-gpu.large-v3-turbo.0d3afafe037c707a` | whisper.cpp | 0.025560 | 0.025462 | +0.38% | Seven matched native ASR windows |

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| HY-MT2 1.8B | GPU (CUDA) | `incomplete.windows-gpu.hy1.8b.5978e3397f81b01c` | llama.cpp | 0.022547 | 0.022190 | +1.58% | First native translation, including context creation |
| HY-MT2 7B | GPU (CUDA) | `incomplete.windows-gpu.hy7b.c266082cbb353e43` | llama.cpp | 0.047944 | 0.045173 | +5.78% | First native translation, including context creation |
| Index-Translate 2B | GPU (CUDA) | `incomplete.windows-gpu.index2b.e0cbe898d6d7bb2d` | llama.cpp | 0.024474 | 0.023176 | +5.30% | First native translation, including context creation |
| Index-Translate 9B | GPU (CUDA) | `incomplete.windows-gpu.index9b.55453202f77038c1` | llama.cpp | 0.036663 | 0.033261 | +9.28% | First native translation, including context creation |
| TranslateGemma 12B | GPU (CUDA) | `incomplete.windows-gpu.tg12b.de8315123b0d9024` | llama.cpp | 0.053674 | 0.049909 | +7.01% | First native translation, including context creation |
| TranslateGemma 4B | GPU (CUDA) | `incomplete.windows-gpu.tg4b.7013f40eb3663903` | llama.cpp | 0.039031 | 0.033301 | +14.68% | First native translation, including context creation |

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| Whisper large-v3 | Metal | `macos-aarch64.whisper_cpp.large-v3.64d182b440b98d5203c4f9bd541544d84c605196c4f7b845dfa11fb23594d1e2` | whisper.cpp | 0.125926 | 0.124809 | +0.89% | One native ASR window after model and state allocation |
| Whisper large-v3-turbo | Metal | `macos-aarch64.whisper_cpp.large-v3-turbo.m5-mel-beam` | whisper.cpp | 0.044165 | 0.043521 | +1.46% | One native ASR window from the selected SDK |
| Canary 1B v2 | Metal | `incomplete.7aa78959681e349f` | transcribe.cpp | 0.027858 | 0.027807 | +0.18% | Seven matching source and OpenCC ASR windows |
| GigaAM v3 | Metal | `incomplete.7b08bfa47819ea4b` | transcribe.cpp | 0.005039 | 0.004833 | +4.08% | Two matching source and OpenCC ASR windows |
| Qwen3-ASR 0.6B | Metal | `incomplete.2694baef76ad571b.m5-qwen06-adaptive-kv` | audio.cpp | 0.050201 | 0.043760 | +12.83% | One native ASR window from the selected SDK |
| Orukeet | Metal | `incomplete.4a96e8dd75481970.m5-orukeet-gates` | NeMo-Speech.cpp | 0.013594 | 0.012983 | +4.50% | One native ASR window and 68 matching word timings |
| Qwen3-ASR 1.7B | Metal | `incomplete.db8426a5110e7cdf` | Swift/MLX | 0.121604 | 0.094596 | +22.21% | Seven matching ASR windows, grouped into three OpenCC calls |

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| Index-Translate 9B | Metal | `incomplete.6c48fac7b7b6ce55` | llama.cpp | 0.144659 | 0.135108 | +6.60% | First native translation, including context creation |
| HY-MT2 1.8B | Metal | `incomplete.3daaa6261a5e52bf` | llama.cpp | 0.050444 | 0.049699 | +1.48% | First native translation, including context creation |
| HY-MT2 7B | Metal | `incomplete.2b91910b09f65d45` | llama.cpp | 0.209032 | 0.187874 | +10.12% | First native translation, including context creation |
| TranslateGemma 4B | Metal | `incomplete.7173ae175de141e3` | llama.cpp | 0.110962 | 0.109704 | +1.13% | First native translation, including context creation |
| TranslateGemma 12B | Metal | `incomplete.85a40440e5261ce0` | llama.cpp | 0.232611 | 0.232279 | +0.14% | First native translation, including context creation |
