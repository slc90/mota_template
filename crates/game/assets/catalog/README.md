# mota_asset_catalog · 素材检查和发布清单

- `src/lib.rs` 导出 `check()`。
- `src/check.rs` 遍历图片、音乐、音效和语音目录，读取图片尺寸和音频信息，一次列出异常文件。检查通过后返回相对于 `assets/` 的文件路径集合，同一文件只收录一次。合成音效无需复制。

在工作区执行 `cargo run --bin Viewer -- --check-assets` 单独检查，执行 `cargo dist` 使用同一份清单发布游戏。
