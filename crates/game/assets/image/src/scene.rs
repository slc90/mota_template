use crate::ImageInfo;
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
            let image = self.load(context.entity.world().resource::<AssetServer>());
            Ok(Sprite::from_image(image))
        });
        bsn! { ~{sprite} }.resolve(context, scene)
    }
}
