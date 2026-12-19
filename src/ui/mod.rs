pub mod button;
pub mod card;
pub mod chip;
pub mod heroui;
pub mod surface;

use nsh_core::prelude::*;

pub(crate) fn register(registry: &mut Registry) {
    registry.module::<heroui::HeroUI>();
    registry.register::<button::Button>();
    registry.register::<card::Card>();
    registry.register::<card::CardHeader>();
    registry.register::<card::CardTitle>();
    registry.register::<card::CardDescription>();
    registry.register::<card::CardContent>();
    registry.register::<card::CardFooter>();
    registry.register::<chip::Chip>();
    registry.register::<surface::Surface>();
    registry.register::<surface::Separator>();
}
