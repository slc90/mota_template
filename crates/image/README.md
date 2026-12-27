# mota_image · 图片与图集

```text
src/
├── lib.rs      # 导出素材定义、加载插件和已加载的图片资源
├── catalog.rs  # 嵌入图片文件，定义静态图片、图集布局与素材分组
├── loader.rs   # 解码图片，按相对路径保存图片和图集布局的句柄
└── scene.rs    # 将静态图片或图集帧作为 Sprite 加入对象场景
```
