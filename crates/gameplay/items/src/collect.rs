use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_attributes::{Defense, Health};
use mota_characters::Hero;
use mota_event::Action;
use mota_interaction::{FloorObjects, Interact, InteractionOutcome};
use mota_inventory::Inventory;
use mota_items::ItemEffect;

/// 拾取道具。
#[derive(Action)]
#[viewer("拾取道具")]
pub struct Collect;
impl Action<Interact> for Collect {
    type Params = (
        Commands<'static, 'static>,
        FloorObjects<'static, 'static>,
        Single<
            'static,
            'static,
            (
                &'static mut Health,
                &'static mut Defense,
                &'static mut Inventory,
            ),
            With<Hero>,
        >,
        Query<'static, 'static, &'static ItemEffect>,
    );
    fn execute(
        &self,
        msg: &Interact,
        (mut commands, floor, hero, items): SystemParamItem<Self::Params>,
    ) -> Result {
        if let Some(entity) = floor.find(msg.0)
            && let Ok(effect) = items.get(entity)
        {
            commands.entity(entity).despawn();
            let (mut health, mut defense, mut inventory) = hero.into_inner();
            inventory.receive(effect.0, &mut health, &mut defense);
            commands.trigger(InteractionOutcome::Pickup(msg.0));
        }
        Ok(())
    }
}
