# mota_audio · 音频素材

```text
src/
├── lib.rs      # 导出素材定义和加载接口
├── catalog.rs  # 定义曲目、短音频与分组，区分文件和合成音效
├── source.rs   # 读取短音频或生成合成音效，提供时长查询
└── stream.rs   # 通过文件流循环播放音乐或单次试听
```
