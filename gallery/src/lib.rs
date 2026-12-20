//! Official 1:1 HeroUI v3.2.9 documentation gallery built on `heroui-nsh`.

mod catalog;
mod components;
mod demo_sources;
mod docs_ref;
mod handbook_ref;
mod highlight;
mod i18n;
mod pages;
mod router;
mod shell;

use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

#[native_module("heroui-gallery/native")]
fn native(registry: &mut Registry) {
    registry.register::<GalleryApp>();
}

#[component]
pub fn GalleryApp() -> impl IntoElement {
    app_window().id("heroui-gallery").content(shell::docs_shell)
}
