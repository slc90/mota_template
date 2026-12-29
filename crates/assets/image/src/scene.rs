use crate::{ImageInfo, LoadedImages};
use bevy::{
    ecs::template::template,
    prelude::*,
    scene::{ResolveContext, ResolveSceneError, ResolvedScene},
};

impl Scene for ImageInfo {
    fn resolve(
        self,
        context: &mut ResolveContext,
        scene: &mut ResolvedScene,
    ) -> Result<(), ResolveSceneError> {
        let sprite = template(move |context| {
            let image = context
                .entity
                .world()
                .resource::<LoadedImages>()
                .image(self)
                .ok_or_else(|| format!("图片未加载：{}", self.image.path))?;
            Ok(Sprite::from_image(image.clone()))
        });
        bsn! { ~{sprite} }.resolve(context, scene)
    }
}
