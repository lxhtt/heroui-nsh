pub mod button;
pub mod card;
pub mod chip;
pub mod display;
pub mod forms;
pub mod helpers;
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
    // Batch 2
    registry.register::<display::Badge>();
    registry.register::<display::BadgeAnchor>();
    registry.register::<display::Avatar>();
    registry.register::<display::AvatarGroup>();
    registry.register::<display::Alert>();
    registry.register::<display::CloseButton>();
    registry.register::<display::Link>();
    registry.register::<display::Kbd>();
    registry.register::<display::Skeleton>();
    registry.register::<display::Spinner>();
    registry.register::<display::EmptyState>();
    registry.register::<display::Typography>();
    registry.register::<display::Header>();
    registry.register::<display::ProgressBar>();
    registry.register::<display::ProgressCircle>();
    registry.register::<display::Meter>();
    // Batch 3
    registry.register::<forms::Label>();
    registry.register::<forms::Description>();
    registry.register::<forms::ErrorMessage>();
    registry.register::<forms::FieldError>();
    registry.register::<forms::Fieldset>();
    registry.register::<forms::Form>();
    registry.register::<forms::Input>();
    registry.register::<forms::TextArea>();
    registry.register::<forms::TextField>();
    registry.register::<forms::InputGroup>();
    registry.register::<forms::SearchField>();
    registry.register::<forms::Checkbox>();
    registry.register::<forms::CheckboxGroup>();
    registry.register::<forms::Radio>();
    registry.register::<forms::RadioGroup>();
    registry.register::<forms::Switch>();
}
