# OpenCC 1.0.0 — Subtitle Edit 5.5.0-beta14 兼容预览

适用宿主为 Subtitle Edit 官方 5.5.0-beta14。两个安装器和 OpenCC 主窗口沿用正式版 1.0.0 产品资源。安装器标题和文件名带兼容预览标识。

| 平台 | 安装包 SHA-256 | 本包验证 |
| --- | --- | --- |
| Windows x64 | `e96dd187b54109f705f1eebe9f7c7e7d99dac291b9e42ed7b2f9fc805a41cd33` | Setup 应用与便携版均通过生产后端发现、安装、安装后身份复核、卸载恢复，原厂文件 6/6 和 8/8 匹配。 |
| macOS ARM64 | `4f9e1be55c339c271ce741305004859b94c18b6a1de47fc11381b531f016f2d1` | 官方 App 通过生产后端发现、计划、安装、恢复及恢复后重新发现。83/83 原厂文件匹配，签名通过。 |

两端主窗口使用已冻结的长预览版本。Mac 安装器沿用正式版终态台账修复，并为 5.5 beta14 使用单独固定的适配器和宿主资源。此前相同接入的菜单、真实识别和同窗回填有桌面证据。此次封包验证覆盖新包的包装后端安装恢复和版本读回。

Windows 安装器为未签名 NSIS，Mac 用现有 ad-hoc 签名。两包用于内部兼容预览验收。

[交付索引](OPENCC-1.0.0-SE-BETA14-PREVIEW-DELIVERY.json) · [源码与构建绑定](SOURCE-AND-BUILD-BINDINGS.json)
