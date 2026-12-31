# viewer_asset_view · 素材查看

```text
src/
├── lib.rs         # 导出视图插件和挂载入口
├── browser.rs     # 挂载各类素材的独立选项卡
├── pictures.rs    # 选中后请求原图，加载完成后居中显示
├── audio_list.rs  # 生成音频分组与表头，按可见行读取文件信息
├── music.rs       # 浏览曲目，选择试听对象
├── player.rs      # 从文件流试听音乐，控制进度和音量
└── sounds.rs      # 在点击试听时加载音效或台词
```
