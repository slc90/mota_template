# mota_image · 图片素材

```text
src/
├── lib.rs      # 导出素材定义、加载插件和已加载的图片资源
├── catalog.rs  # 嵌入图片文件，定义原图与图片分组
├── loader.rs   # 解码图片，按相对路径保存原图句柄
└── scene.rs    # 将整张图片作为 Sprite 加入对象场景
```
