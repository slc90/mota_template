use bevy::{
    asset::io::embedded::EmbeddedAssetRegistry,
    prelude::*,
    shader::ShaderRef,
    sprite_render::{Material2d, SpriteMeshMaterial},
};

// Bevy 0.20.1 的精灵着色器将 instance_index
// 绑定到 let，Naga 30.0.2 输出 HLSL 时会重复加上批次起始偏移，导致后续批次丢失。
// 用局部变量只读取一次内置索引。升级 Bevy 或 Naga 时复查多种精灵叠放的地图。
/// 在 DefaultPlugins 注册着色器后修正 DX12 下的精灵批次偏移。
pub fn prepare_sprite_shader(world: &World) -> Result {
    let ShaderRef::Path(path) = SpriteMeshMaterial::vertex_shader() else {
        return Err("无法定位精灵顶点着色器".into());
    };
    let registry = world.resource::<EmbeddedAssetRegistry>();
    let data = registry
        .remove_asset(path.path())
        .ok_or("缺少内置精灵着色器")?;
    let source = std::str::from_utf8(data.value())?;
    let adjusted = source.replacen(
        "let instance_index = vertex.instance_index;",
        "var instance_index = vertex.instance_index;",
        1,
    );
    if adjusted == source {
        tracing::warn!("精灵着色器已变化，需复查 DX12 下的批次起始偏移");
    }
    registry.insert_asset(path.path().into(), path.path(), adjusted.into_bytes());
    Ok(())
}
